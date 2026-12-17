//! Chapitre III.6 : le catalogue exposé en HTTP, et un service de paiement
//! simulé, tous deux avec axum.

use axum::extract::{ConnectInfo, Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Produit {
    pub id: u32,
    pub nom: String,
    pub prix_centimes: u64,
    pub stock: u32,
}

#[derive(Debug, Deserialize)]
pub struct NouvelleCommande {
    pub produit: u32,
    pub quantite: u32,
}

/// Les erreurs de l'API, et le statut HTTP de chacune.
#[derive(Debug)]
pub enum ErreurApi {
    ProduitInconnu(u32),
    StockInsuffisant { produit: u32, disponible: u32 },
}

impl IntoResponse for ErreurApi {
    fn into_response(self) -> Response {
        let (statut, message) = match self {
            ErreurApi::ProduitInconnu(id) => {
                (StatusCode::NOT_FOUND, format!("produit {id} inconnu"))
            }
            ErreurApi::StockInsuffisant {
                produit,
                disponible,
            } => (
                StatusCode::CONFLICT,
                format!("stock insuffisant pour le produit {produit} : {disponible} disponibles"),
            ),
        };
        (statut, Json(serde_json::json!({ "erreur": message }))).into_response()
    }
}

#[derive(Default)]
pub struct Catalogue {
    produits: Mutex<Vec<Produit>>,
    prochaine_commande: Mutex<u32>,
    /// Les connexions TCP vues : une par port client.
    pub connexions: Mutex<HashSet<SocketAddr>>,
}

impl Catalogue {
    pub fn exemple() -> Arc<Self> {
        let produits = [
            ("Moulin à café", 3490, 1),
            ("Filtres papier", 10, 500),
            ("Bouilloire", 4900, 12),
        ];
        Arc::new(Catalogue {
            produits: Mutex::new(
                produits
                    .iter()
                    .enumerate()
                    .map(|(i, &(nom, prix_centimes, stock))| Produit {
                        id: i as u32 + 1,
                        nom: nom.into(),
                        prix_centimes,
                        stock,
                    })
                    .collect(),
            ),
            prochaine_commande: Mutex::new(1000),
            connexions: Mutex::default(),
        })
    }
}

async fn lister(State(c): State<Arc<Catalogue>>) -> Json<Vec<Produit>> {
    Json(c.produits.lock().unwrap().clone())
}

async fn produit(
    State(c): State<Arc<Catalogue>>,
    ConnectInfo(client): ConnectInfo<SocketAddr>,
    Path(id): Path<u32>,
) -> Result<Json<Produit>, ErreurApi> {
    c.connexions.lock().unwrap().insert(client);
    let produits = c.produits.lock().unwrap();
    let p = produits.iter().find(|p| p.id == id);
    p.cloned().map(Json).ok_or(ErreurApi::ProduitInconnu(id))
}

async fn commander(
    State(c): State<Arc<Catalogue>>,
    Json(demande): Json<NouvelleCommande>,
) -> Result<impl IntoResponse, ErreurApi> {
    let mut produits = c.produits.lock().unwrap();
    let p = produits
        .iter_mut()
        .find(|p| p.id == demande.produit)
        .ok_or(ErreurApi::ProduitInconnu(demande.produit))?;
    if p.stock < demande.quantite {
        return Err(ErreurApi::StockInsuffisant {
            produit: p.id,
            disponible: p.stock,
        });
    }
    p.stock -= demande.quantite;
    let mut numero = c.prochaine_commande.lock().unwrap();
    *numero += 1;
    let total = p.prix_centimes * demande.quantite as u64;
    Ok((
        StatusCode::CREATED,
        [(header::LOCATION, format!("/commandes/{numero}"))],
        Json(serde_json::json!({ "numero": *numero, "total_centimes": total })),
    ))
}

/// Les routes du catalogue.
pub fn catalogue(etat: Arc<Catalogue>) -> Router {
    Router::new()
        .route("/produits", get(lister))
        .route("/produits/{id}", get(produit))
        .route("/commandes", post(commander))
        .with_state(etat)
}

/// Démarre un routeur sur un port libre de 127.0.0.1 ; rend son adresse.
pub async fn demarrer(routeur: Router) -> SocketAddr {
    let ecoute = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let adresse = ecoute.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(
            ecoute,
            routeur.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap()
    });
    adresse
}

// ---- Le service de paiement simulé ----

#[derive(Debug, Serialize, Deserialize)]
pub struct DemandePaiement {
    pub commande: u32,
    pub montant_centimes: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Recu {
    pub paiement: String,
}

#[derive(Default)]
pub struct Banque {
    tentatives: Mutex<HashMap<u32, u32>>,
    cles: Mutex<HashSet<String>>,
    /// Les débits réellement effectués, par commande.
    pub debits: Mutex<Vec<u32>>,
}

/// Le comportement du service dépend du numéro de commande, pour une
/// démonstration reproductible : 2 est refusée une fois pour surcharge ;
/// 3 et 5 sont lentes (700 ms), et leur débit, confié à une tâche, va au bout
/// même si le client est parti ; 6 est lente et traitée dans le gestionnaire.
async fn payer(
    State(b): State<Arc<Banque>>,
    entetes: HeaderMap,
    Json(demande): Json<DemandePaiement>,
) -> Result<Json<Recu>, (StatusCode, String)> {
    let commande = demande.commande;
    let tentative = {
        let mut t = b.tentatives.lock().unwrap();
        let n = t.entry(commande).or_insert(0);
        *n += 1;
        *n
    };
    if demande.montant_centimes > 100_000 {
        return Err((StatusCode::PAYMENT_REQUIRED, "plafond dépassé".into()));
    }
    if commande == 2 && tentative == 1 {
        return Err((StatusCode::SERVICE_UNAVAILABLE, "surcharge".into()));
    }
    let cle = entetes
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(String::from);
    if commande == 3 || commande == 5 {
        let b = Arc::clone(&b);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(700)).await;
            b.debiter(commande, cle);
        })
        .await
        .unwrap();
    } else {
        if commande == 6 {
            tokio::time::sleep(Duration::from_millis(700)).await;
        }
        b.debiter(commande, cle);
    }
    Ok(Json(Recu {
        paiement: format!("pay-{commande}"),
    }))
}

impl Banque {
    /// Débite, sauf si la même clé d'idempotence a déjà été vue.
    fn debiter(&self, commande: u32, cle: Option<String>) {
        let premiere_fois = match cle {
            Some(cle) => self.cles.lock().unwrap().insert(cle),
            None => true,
        };
        if premiere_fois {
            self.debits.lock().unwrap().push(commande);
        }
    }
}

pub fn banque(etat: Arc<Banque>) -> Router {
    Router::new()
        .route("/paiements", post(payer))
        .with_state(etat)
}
