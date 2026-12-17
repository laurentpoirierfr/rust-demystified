//! Chapitre II.7 : commander un produit, et tout ce qui peut échouer.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

/// Un produit du catalogue.
pub struct Produit {
    pub reference: &'static str,
    pub nom: &'static str,
    pub centimes: u32,
    pub stock: u32,
}

/// Le catalogue de la démonstration.
pub fn catalogue() -> Vec<Produit> {
    vec![
        Produit {
            reference: "MOU-01",
            nom: "Moulin",
            centimes: 3490,
            stock: 1,
        },
        Produit {
            reference: "FIL-10",
            nom: "Filtre",
            centimes: 20,
            stock: 500,
        },
        Produit {
            reference: "CAF-03",
            nom: "Café en grains",
            centimes: 1010,
            stock: 40,
        },
    ]
}

/// L'erreur du service de paiement : une autre bibliothèque, d'autres erreurs.
#[derive(Debug, PartialEq)]
pub enum ErreurPaiement {
    Refuse { motif: String },
    Injoignable,
}

impl fmt::Display for ErreurPaiement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErreurPaiement::Refuse { motif } => write!(f, "paiement refusé : {motif}"),
            ErreurPaiement::Injoignable => write!(f, "service de paiement injoignable"),
        }
    }
}

impl Error for ErreurPaiement {}

/// Le service de paiement simulé : la carte décide de la réponse.
pub fn payer(centimes: u32, carte: &str) -> Result<String, ErreurPaiement> {
    match carte {
        "4000-0000" => Err(ErreurPaiement::Refuse {
            motif: "provision insuffisante".into(),
        }),
        "hors-ligne" => Err(ErreurPaiement::Injoignable),
        _ => Ok(format!("PAY-{centimes}")),
    }
}

/// Tout ce qui peut empêcher une commande, écrit à la main.
#[derive(Debug)]
pub enum ErreurCommande {
    Quantite(ParseIntError),
    ProduitInconnu(String),
    StockInsuffisant {
        produit: String,
        demande: u32,
        disponible: u32,
    },
    Paiement(ErreurPaiement),
}

impl fmt::Display for ErreurCommande {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErreurCommande::Quantite(_) => write!(f, "quantité illisible"),
            ErreurCommande::ProduitInconnu(r) => write!(f, "produit inconnu : {r}"),
            ErreurCommande::StockInsuffisant {
                produit,
                demande,
                disponible,
            } => {
                write!(
                    f,
                    "stock insuffisant pour {produit} : {demande} demandés, {disponible} en stock"
                )
            }
            ErreurCommande::Paiement(_) => write!(f, "le paiement a échoué"),
        }
    }
}

impl Error for ErreurCommande {
    /// L'erreur d'origine, quand il y en a une.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ErreurCommande::Quantite(e) => Some(e),
            ErreurCommande::Paiement(e) => Some(e),
            _ => None,
        }
    }
}

impl From<ParseIntError> for ErreurCommande {
    fn from(e: ParseIntError) -> Self {
        ErreurCommande::Quantite(e)
    }
}

impl From<ErreurPaiement> for ErreurCommande {
    fn from(e: ErreurPaiement) -> Self {
        ErreurCommande::Paiement(e)
    }
}

/// Le reçu d'une commande acceptée.
#[derive(Debug)]
pub struct Recu {
    pub produit: &'static str,
    pub quantite: u32,
    pub paiement: String,
}

/// Commande `quantite` (saisie en texte) du produit `reference`, payée avec
/// `carte`. Chaque `?` rend l'erreur à l'appelant, convertie par `From`.
pub fn commander(
    catalogue: &[Produit],
    reference: &str,
    quantite: &str,
    carte: &str,
) -> Result<Recu, ErreurCommande> {
    let quantite: u32 = quantite.trim().parse()?;
    let produit = catalogue
        .iter()
        .find(|p| p.reference == reference)
        .ok_or_else(|| ErreurCommande::ProduitInconnu(reference.to_string()))?;
    if produit.stock < quantite {
        return Err(ErreurCommande::StockInsuffisant {
            produit: produit.nom.to_string(),
            demande: quantite,
            disponible: produit.stock,
        });
    }
    let paiement = payer(produit.centimes * quantite, carte)?;
    Ok(Recu {
        produit: produit.nom,
        quantite,
        paiement,
    })
}

/// La même erreur, déclarée avec thiserror : les mêmes messages, les mêmes
/// conversions, la même source, écrits par la macro.
pub mod avec_thiserror {
    use super::ErreurPaiement;
    use std::num::ParseIntError;

    #[derive(Debug, thiserror::Error)]
    pub enum ErreurCommande {
        #[error("quantité illisible")]
        Quantite(#[from] ParseIntError),
        #[error("produit inconnu : {0}")]
        ProduitInconnu(String),
        #[error("stock insuffisant pour {produit} : {demande} demandés, {disponible} en stock")]
        StockInsuffisant {
            produit: String,
            demande: u32,
            disponible: u32,
        },
        #[error("le paiement a échoué")]
        Paiement(#[from] ErreurPaiement),
    }
}

/// Affiche une erreur et toute la chaîne de ses sources.
pub fn chaine(erreur: &dyn Error) -> String {
    let mut texte = erreur.to_string();
    let mut source = erreur.source();
    while let Some(e) = source {
        texte.push_str(&format!(" ← {e}"));
        source = e.source();
    }
    texte
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_deux_versions_disent_la_meme_chose() {
        let e = "deux".parse::<u32>().unwrap_err();
        let manuel = ErreurCommande::from(e.clone());
        let derive = avec_thiserror::ErreurCommande::from(e);
        assert_eq!(chaine(&manuel), chaine(&derive));
        let p = ErreurPaiement::Injoignable;
        assert_eq!(
            chaine(&ErreurCommande::from(p)),
            chaine(&avec_thiserror::ErreurCommande::from(
                ErreurPaiement::Injoignable
            ))
        );
    }
}
