//! VI.8.3 : les traits de la bibliothèque standard pour un produit.

use std::fmt;

/// L'ordre des champs fait l'ordre de tri dérivé : prix, puis nom.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Produit {
    pub prix_centimes: u64,
    pub nom: String,
}

impl fmt::Display for Produit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} à {},{:02} €",
            self.nom,
            self.prix_centimes / 100,
            self.prix_centimes % 100
        )
    }
}

impl From<(&str, u64)> for Produit {
    fn from((nom, prix_centimes): (&str, u64)) -> Self {
        Produit {
            prix_centimes,
            nom: nom.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn affichage_et_conversion() {
        let p: Produit = ("Théière en fonte", 4590).into();
        assert_eq!(p.to_string(), "Théière en fonte à 45,90 €");
        assert_eq!(
            Produit::default(),
            Produit {
                prix_centimes: 0,
                nom: String::new()
            }
        );
    }

    #[test]
    fn tri_par_prix_puis_nom() {
        let mut v: Vec<Produit> = vec![
            ("Moulin", 3490).into(),
            ("Bougie", 1890).into(),
            ("Arrosoir", 3490).into(),
        ];
        v.sort();
        let noms: Vec<&str> = v.iter().map(|p| p.nom.as_str()).collect();
        assert_eq!(noms, ["Bougie", "Arrosoir", "Moulin"]);
    }

    #[test]
    fn doublons_retires() {
        let set: HashSet<Produit> = [("Moulin", 3490).into(), ("Moulin", 3490).into()]
            .into_iter()
            .collect();
        assert_eq!(set.len(), 1);
    }
}
