//! Les produits et leurs références.

use serde::Serialize;

/// Une référence produit valide : trois majuscules, un tiret, quatre chiffres.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct Reference(String);

/// La raison du refus d'une référence.
#[derive(Debug, PartialEq, Eq)]
pub struct ReferenceInvalide(pub String);

impl TryFrom<&str> for Reference {
    type Error = ReferenceInvalide;

    fn try_from(texte: &str) -> Result<Self, Self::Error> {
        let valide = texte.len() == 8
            && texte[..3].chars().all(|c| c.is_ascii_uppercase())
            && &texte[3..4] == "-"
            && texte[4..].chars().all(|c| c.is_ascii_digit());
        if valide {
            Ok(Reference(texte.to_string()))
        } else {
            Err(ReferenceInvalide(texte.to_string()))
        }
    }
}

impl Reference {
    /// La référence, en texte.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Un produit du catalogue.
#[derive(Clone, Debug, Serialize)]
pub struct Produit {
    /// Sa référence.
    pub reference: Reference,
    /// Son nom, pour les clients.
    pub nom: String,
    /// Son prix, en centimes.
    pub prix_centimes: u64,
}

#[cfg(test)]
mod tests {
    use super::Reference;

    #[test]
    fn reference_valide_ou_non() {
        assert!(Reference::try_from("CAF-0042").is_ok());
        assert!(Reference::try_from("caf-0042").is_err());
        assert!(Reference::try_from("CAF-42").is_err());
    }
}
