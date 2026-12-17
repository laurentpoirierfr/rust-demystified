//! Le calcul du total d'un panier, avec des montants décimaux exacts.

use rust_decimal::Decimal;
use std::fmt;
use std::str::FromStr;

/// Une ligne du panier : un produit, une quantité, un prix unitaire.
#[derive(Debug, PartialEq)]
pub struct Ligne {
    pub produit: String,
    pub quantite: u32,
    pub prix: Decimal,
}

/// Ce qui peut être faux dans une ligne.
#[derive(Debug, PartialEq)]
pub enum ErreurLigne {
    Format,
    Quantite(String),
    Prix(String),
}

impl fmt::Display for ErreurLigne {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErreurLigne::Format => write!(f, "format attendu produit:quantité:prix"),
            ErreurLigne::Quantite(q) => write!(f, "quantité invalide : {q}"),
            ErreurLigne::Prix(p) => write!(f, "prix invalide : {p}"),
        }
    }
}

impl std::error::Error for ErreurLigne {}

/// Lit une ligne écrite « produit:quantité:prix ».
///
/// ```
/// use panier::lire_ligne;
///
/// let ligne = lire_ligne("Filtre:3:4.50").unwrap();
/// assert_eq!(ligne.produit, "Filtre");
/// assert_eq!(ligne.quantite, 3);
/// ```
pub fn lire_ligne(texte: &str) -> Result<Ligne, ErreurLigne> {
    let mut morceaux = texte.rsplitn(3, ':');
    let (Some(prix), Some(quantite), Some(produit)) =
        (morceaux.next(), morceaux.next(), morceaux.next())
    else {
        return Err(ErreurLigne::Format);
    };
    Ok(Ligne {
        produit: produit.to_string(),
        quantite: quantite
            .parse()
            .map_err(|_| ErreurLigne::Quantite(quantite.to_string()))?,
        prix: Decimal::from_str(prix).map_err(|_| ErreurLigne::Prix(prix.to_string()))?,
    })
}

/// Le total du panier : la somme des quantités multipliées par les prix.
pub fn total(lignes: &[Ligne]) -> Decimal {
    lignes
        .iter()
        .map(|l| Decimal::from(l.quantite) * l.prix)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuse_une_quantite_en_lettres() {
        assert_eq!(
            lire_ligne("Filtre:trois:4.50"),
            Err(ErreurLigne::Quantite("trois".into()))
        );
    }

    #[test]
    fn accepte_deux_points_dans_le_nom() {
        let ligne = lire_ligne("Moulin : modèle 2:1:34.90").unwrap();
        assert_eq!(ligne.produit, "Moulin : modèle 2");
    }
}
