//! Rust et l'IA, pour la boutique : un modèle de langage et un modèle de
//! plongements exécutés en local avec candle, et un serveur MCP qui donne à un
//! assistant l'accès au catalogue.

use std::error::Error;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::generation::{LogitsProcessor, Sampling};
use candle_transformers::models::{bert, qwen2};
use rmcp::handler::server::{router::tool::ToolRouter, wrapper::Parameters};
use rmcp::model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig};
use rmcp::{ErrorData, ServerHandler, schemars, tool, tool_handler, tool_router};
use serde::{Deserialize, Serialize};
use tokenizers::{DecodeOptions, EncodeOptions, Tokenizer};

pub type Resultat<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// Télécharge des fichiers d'un modèle public, une fois : ils restent dans le
/// cache local (~/.cache/huggingface).
pub async fn telecharger(depot: &str, fichiers: &[&str]) -> Resultat<Vec<PathBuf>> {
    let (proprietaire, nom) = depot.split_once('/').expect("propriétaire/nom");
    let modele = hf_hub::HFClient::new()?.model(proprietaire, nom);
    let mut chemins = Vec::new();
    for f in fichiers {
        chemins.push(modele.download_file().filename(*f).send().await?);
    }
    Ok(chemins)
}

// ---------------------------------------------------------------------------
// Le modèle de langage

pub const QWEN: &str = "Qwen/Qwen2.5-0.5B-Instruct";
const FIN_DE_TOUR: u32 = 151645; // <|im_end|>
const FIN_DE_TEXTE: u32 = 151643; // <|endoftext|>

pub struct Generateur {
    pub jetons: Tokenizer,
    modele: qwen2::ModelForCausalLM,
    appareil: Device,
}

/// Ce qu'une génération a produit, et combien de temps elle a pris.
pub struct Reponse {
    pub texte: String,
    pub jetons_entree: usize,
    pub jetons_sortie: usize,
    pub premier_jeton: Duration,
    pub duree: Duration,
}

impl Generateur {
    pub async fn charger() -> Resultat<Self> {
        let f = telecharger(
            QWEN,
            &["config.json", "tokenizer.json", "model.safetensors"],
        )
        .await?;
        let config: qwen2::Config = serde_json::from_slice(&std::fs::read(&f[0])?)?;
        let jetons = tokenizers::from_file(&f[1])?;
        let appareil = Device::Cpu;
        // Les poids sont en bf16 ; le processeur calcule en f32.
        let vb = unsafe { VarBuilder::from_mmaped_safetensors(&[&f[2]], DType::F32, &appareil)? };
        let modele = qwen2::ModelForCausalLM::new(&config, vb)?;
        Ok(Generateur {
            jetons,
            modele,
            appareil,
        })
    }

    /// Complète `invite`, jeton par jeton, jusqu'à la fin du tour ou `max`
    /// jetons. `Sampling::ArgMax` choisit toujours le jeton le plus probable.
    pub fn generer(
        &mut self,
        invite: &str,
        max: usize,
        tirage: Sampling,
        graine: u64,
    ) -> Resultat<Reponse> {
        let debut = Instant::now();
        self.modele.clear_kv_cache();
        let mut contexte = self
            .jetons
            .encode(invite, &EncodeOptions::no_specials())
            .wait()?[0]
            .ids()
            .to_vec();
        let jetons_entree = contexte.len();
        let mut choix = LogitsProcessor::from_sampling(graine, tirage);
        let mut produits = Vec::new();
        let mut premier_jeton = Duration::ZERO;
        let mut position = 0;
        while produits.len() < max {
            // Le premier passage lit toute l'invite ; les suivants, le seul
            // dernier jeton : le reste est dans le cache des clés et valeurs.
            let nouveaux = &contexte[position..];
            let entree = Tensor::new(nouveaux, &self.appareil)?.unsqueeze(0)?;
            let logits = self
                .modele
                .forward(&entree, position)?
                .squeeze(0)?
                .squeeze(0)?;
            position = contexte.len();
            let jeton = choix.sample(&logits)?;
            if produits.is_empty() {
                premier_jeton = debut.elapsed();
            }
            if jeton == FIN_DE_TOUR || jeton == FIN_DE_TEXTE {
                break;
            }
            produits.push(jeton);
            contexte.push(jeton);
        }
        Ok(Reponse {
            texte: self.jetons.decode(&produits, &DecodeOptions::default())?,
            jetons_entree,
            jetons_sortie: produits.len(),
            premier_jeton,
            duree: debut.elapsed(),
        })
    }
}

/// Le format de conversation du modèle : des tours balisés.
pub fn tour(role: &str, texte: &str) -> String {
    format!("<|im_start|>{role}\n{texte}<|im_end|>\n")
}

pub fn invite(systeme: &str, question: &str) -> String {
    tour("system", systeme) + &tour("user", question) + "<|im_start|>assistant\n"
}

// ---------------------------------------------------------------------------
// Les plongements

pub const E5: [&str; 3] = [
    "intfloat/multilingual-e5-small",
    "intfloat/multilingual-e5-base",
    "intfloat/multilingual-e5-large",
];

pub struct Plongeur {
    jetons: Tokenizer,
    modele: bert::BertModel,
    appareil: Device,
}

impl Plongeur {
    pub async fn charger(depot: &str) -> Resultat<Self> {
        let f = telecharger(
            depot,
            &["config.json", "tokenizer.json", "model.safetensors"],
        )
        .await?;
        let config: bert::Config = serde_json::from_slice(&std::fs::read(&f[0])?)?;
        let jetons = tokenizers::from_file(&f[1])?;
        let appareil = Device::Cpu;
        let vb = unsafe { VarBuilder::from_mmaped_safetensors(&[&f[2]], DType::F32, &appareil)? };
        let modele = bert::BertModel::load(vb, &config)?;
        Ok(Plongeur {
            jetons,
            modele,
            appareil,
        })
    }

    /// Un vecteur de 384 nombres, de norme 1, qui représente le sens du
    /// texte : la moyenne des vecteurs de ses jetons.
    pub fn plonger(&self, texte: &str) -> Resultat<Vec<f32>> {
        let ids = self
            .jetons
            .encode(texte, &EncodeOptions::default())
            .wait()?[0]
            .ids()
            .to_vec();
        let entree = Tensor::new(ids.as_slice(), &self.appareil)?.unsqueeze(0)?;
        let types = entree.zeros_like()?;
        let sortie = self.modele.forward(&entree, &types, None)?; // [1, jetons, 384]
        let moyenne = sortie.mean(1)?.squeeze(0)?;
        let norme = moyenne.sqr()?.sum_all()?.sqrt()?;
        Ok(moyenne.broadcast_div(&norme)?.to_vec1()?)
    }
}

/// Le cosinus de deux vecteurs de norme 1 : 1 pour un même sens.
pub fn similarite(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

// ---------------------------------------------------------------------------
// Le catalogue

#[derive(Clone, Serialize)]
pub struct Produit {
    pub reference: &'static str,
    pub nom: &'static str,
    pub description: &'static str,
    pub prix_centimes: u32,
    pub stock: u32,
}

pub fn catalogue() -> Vec<Produit> {
    let p = |reference, nom, description, prix_centimes, stock| Produit {
        reference,
        nom,
        description,
        prix_centimes,
        stock,
    };
    vec![
        p(
            "CAF-0042",
            "Moulin à café manuel",
            "Meule conique en céramique, corps en hêtre, réglage de la mouture.",
            3490,
            4,
        ),
        p(
            "CAF-0108",
            "Cafetière à piston",
            "Verre borosilicaté et inox, un litre, filtre à maille fine.",
            2990,
            12,
        ),
        p(
            "CAF-0215",
            "Café en grains d'Éthiopie",
            "Torréfaction légère, notes florales et d'agrumes, sachet de 250 g.",
            1150,
            40,
        ),
        p(
            "THE-0007",
            "Théière en fonte",
            "Fonte émaillée, 0,8 litre, infuseur amovible.",
            4590,
            2,
        ),
        p(
            "THE-0031",
            "Thé vert sencha",
            "Feuilles du Japon, récolte de printemps, boîte de 100 g.",
            890,
            25,
        ),
        p(
            "CUI-0350",
            "Balance de cuisine",
            "Précision au gramme, plateau en verre, jusqu'à 5 kg.",
            1990,
            8,
        ),
        p(
            "CUI-0412",
            "Planche à découper",
            "Bois d'olivier massif, 40 × 25 cm.",
            3900,
            6,
        ),
        p(
            "CUI-0566",
            "Couteau de chef",
            "Lame de 20 cm en acier japonais, manche en noyer.",
            8900,
            3,
        ),
        p(
            "MAI-0203",
            "Bougie parfumée",
            "Cire de soja, parfum figue et cèdre, 40 heures.",
            1890,
            15,
        ),
        p(
            "MAI-0247",
            "Plaid en laine",
            "Laine mérinos, 130 × 170 cm, gris chiné.",
            6900,
            5,
        ),
        p(
            "JAR-0019",
            "Arrosoir en zinc",
            "Cinq litres, pomme amovible, pour le jardin ou le balcon.",
            3290,
            7,
        ),
        p(
            "JAR-0084",
            "Graines de basilic",
            "Basilic grand vert, sachet de 300 graines, culture en pot.",
            290,
            60,
        ),
    ]
}

// ---------------------------------------------------------------------------
// Le serveur MCP

#[derive(Deserialize, schemars::JsonSchema)]
pub struct DemandeProduit {
    /// La référence du produit, par exemple CAF-0042.
    pub reference: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub struct DemandeRecherche {
    /// Un mot du nom ou de la description, par exemple « thé ».
    pub mot: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub struct DemandeReservation {
    /// La référence du produit.
    pub reference: String,
    /// Le nombre d'articles à réserver.
    pub quantite: u32,
}

/// Le catalogue et le stock de la boutique, servis à un assistant.
#[derive(Clone)]
pub struct Boutique {
    produits: Arc<Mutex<Vec<Produit>>>,
    tool_router: ToolRouter<Self>,
}

impl Default for Boutique {
    fn default() -> Self {
        Boutique {
            produits: Arc::new(Mutex::new(catalogue())),
            tool_router: Self::tool_router(),
        }
    }
}

fn erreur(message: String) -> Result<CallToolResult, ErrorData> {
    Ok(CallToolResult::error(vec![ContentBlock::text(message)]))
}

#[tool_router]
impl Boutique {
    #[tool(
        description = "Donne le nom, le prix en centimes et le stock d'un produit.",
        annotations(read_only_hint = true)
    )]
    fn consulter_produit(
        &self,
        Parameters(d): Parameters<DemandeProduit>,
    ) -> Result<CallToolResult, ErrorData> {
        let produits = self.produits.lock().unwrap();
        match produits.iter().find(|p| p.reference == d.reference) {
            Some(p) => Ok(CallToolResult::success(vec![ContentBlock::json(p)?])),
            None => erreur(format!("référence inconnue : {}", d.reference)),
        }
    }

    #[tool(
        description = "Cherche les produits dont le nom ou la description contient un mot.",
        annotations(read_only_hint = true)
    )]
    fn rechercher_produits(
        &self,
        Parameters(d): Parameters<DemandeRecherche>,
    ) -> Result<CallToolResult, ErrorData> {
        let mot = d.mot.to_lowercase();
        let produits = self.produits.lock().unwrap();
        let trouves: Vec<_> = produits
            .iter()
            .filter(|p| {
                p.nom.to_lowercase().contains(&mot) || p.description.to_lowercase().contains(&mot)
            })
            .map(|p| serde_json::json!({"reference": p.reference, "nom": p.nom}))
            .collect();
        Ok(CallToolResult::success(vec![ContentBlock::json(trouves)?]))
    }

    #[tool(
        description = "Réserve des articles en stock pour une commande.",
        annotations(read_only_hint = false, destructive_hint = false)
    )]
    fn reserver(
        &self,
        Parameters(d): Parameters<DemandeReservation>,
    ) -> Result<CallToolResult, ErrorData> {
        let mut produits = self.produits.lock().unwrap();
        let Some(p) = produits.iter_mut().find(|p| p.reference == d.reference) else {
            return erreur(format!("référence inconnue : {}", d.reference));
        };
        if d.quantite == 0 || d.quantite > p.stock {
            return erreur(format!(
                "stock insuffisant : {} demandés, {} en stock",
                d.quantite, p.stock
            ));
        }
        p.stock -= d.quantite;
        Ok(CallToolResult::success(vec![ContentBlock::text(format!(
            "{} {} réservés, reste {}",
            d.quantite, p.reference, p.stock
        ))]))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Boutique {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("boutique", "0.1.0"))
            .with_instructions("Le catalogue et le stock de la boutique en ligne.")
    }
}
