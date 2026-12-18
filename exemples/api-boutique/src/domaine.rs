//! Le domaine : ce qu'est un produit valide. Aucune dépendance au web.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Un produit du catalogue, tel que l'API le renvoie.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq)]
pub struct Produit {
    /// Trois majuscules, un tiret, quatre chiffres.
    #[schema(example = "CAF-0042")]
    pub reference: String,
    #[schema(example = "Moulin à café")]
    pub nom: String,
    /// Prix en centimes, strictement positif.
    #[schema(example = 3490)]
    pub prix_centimes: u64,
    #[schema(example = 12)]
    pub stock: u32,
}

/// Le corps d'une création, tel que le client l'envoie : rien n'est encore vérifié.
/// Les règles sont décrites pour le contrat, et vérifiées par `TryFrom`.
#[derive(Debug, Deserialize, ToSchema)]
pub struct NouveauProduit {
    #[schema(example = "CAF-0042", pattern = "^[A-Z]{3}-[0-9]{4}$")]
    pub reference: String,
    #[schema(example = "Moulin à café", min_length = 1, max_length = 80)]
    pub nom: String,
    #[schema(example = 3490, minimum = 1)]
    pub prix_centimes: u64,
    #[schema(example = 12, maximum = 10000)]
    pub stock: u32,
}

/// Une erreur de validation, rattachée à un champ.
#[derive(Debug, Clone, Serialize, ToSchema, PartialEq)]
pub struct ErreurChamp {
    #[schema(example = "prix_centimes")]
    pub champ: &'static str,
    #[schema(example = "doit être strictement positif")]
    pub message: String,
}

fn erreur(champ: &'static str, message: impl Into<String>) -> ErreurChamp {
    ErreurChamp {
        champ,
        message: message.into(),
    }
}

pub fn reference_valide(r: &str) -> bool {
    let b = r.as_bytes();
    b.len() == 8
        && b[..3].iter().all(u8::is_ascii_uppercase)
        && b[3] == b'-'
        && b[4..].iter().all(u8::is_ascii_digit)
}

/// Valider, c'est construire un `Produit` ou dire **tout** ce qui ne va pas :
/// le client corrige en une fois, pas champ après champ.
impl TryFrom<NouveauProduit> for Produit {
    type Error = Vec<ErreurChamp>;

    fn try_from(n: NouveauProduit) -> Result<Self, Self::Error> {
        let mut erreurs = Vec::new();
        if !reference_valide(&n.reference) {
            erreurs.push(erreur(
                "reference",
                "attendu : trois majuscules, un tiret, quatre chiffres",
            ));
        }
        let nom = n.nom.trim();
        match nom.chars().count() {
            0 => erreurs.push(erreur("nom", "obligatoire")),
            1..=80 => {}
            l => erreurs.push(erreur("nom", format!("80 caractères au plus, reçu {l}"))),
        }
        if n.prix_centimes == 0 {
            erreurs.push(erreur("prix_centimes", "doit être strictement positif"));
        }
        if n.stock > 10_000 {
            erreurs.push(erreur("stock", "10 000 au plus"));
        }
        if erreurs.is_empty() {
            Ok(Produit {
                reference: n.reference,
                nom: nom.to_string(),
                prix_centimes: n.prix_centimes,
                stock: n.stock,
            })
        } else {
            Err(erreurs)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_nom_est_rogne() {
        let n = NouveauProduit {
            reference: "CAF-0042".into(),
            nom: "  Moulin ".into(),
            prix_centimes: 1,
            stock: 0,
        };
        assert_eq!(Produit::try_from(n).unwrap().nom, "Moulin");
    }

    #[test]
    fn un_nom_de_81_caracteres_est_refuse() {
        let n = NouveauProduit {
            reference: "CAF-0042".into(),
            nom: "é".repeat(81),
            prix_centimes: 1,
            stock: 0,
        };
        assert_eq!(
            Produit::try_from(n).unwrap_err()[0].message,
            "80 caractères au plus, reçu 81"
        );
    }
}
