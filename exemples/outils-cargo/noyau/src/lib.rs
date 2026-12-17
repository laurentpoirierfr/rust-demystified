//! Le noyau de la boutique : le catalogue, les commandes et le chiffre
//! d'affaires, en montants décimaux exacts.

use rust_decimal::Decimal;
use std::collections::BTreeMap;

/// Un produit du catalogue.
pub struct Produit {
    pub nom: &'static str,
    pub categorie: &'static str,
    /// Prix unitaire en centimes.
    pub centimes: i64,
}

/// Le catalogue de la boutique.
pub const CATALOGUE: [Produit; 8] = [
    Produit {
        nom: "Café en grains",
        categorie: "café",
        centimes: 1010,
    },
    Produit {
        nom: "Café moulu",
        categorie: "café",
        centimes: 890,
    },
    Produit {
        nom: "Thé vert",
        categorie: "thé",
        centimes: 650,
    },
    Produit {
        nom: "Thé noir",
        categorie: "thé",
        centimes: 590,
    },
    Produit {
        nom: "Filtre",
        categorie: "accessoire",
        centimes: 20,
    },
    Produit {
        nom: "Moulin",
        categorie: "matériel",
        centimes: 3490,
    },
    Produit {
        nom: "Théière",
        categorie: "matériel",
        centimes: 2450,
    },
    Produit {
        nom: "Tasse",
        categorie: "accessoire",
        centimes: 790,
    },
];

/// Une ligne de commande : un produit du catalogue et une quantité.
pub struct Ligne {
    pub produit: &'static Produit,
    pub quantite: u32,
}

impl Ligne {
    /// Le montant de la ligne : quantité × prix unitaire.
    pub fn montant(&self) -> Decimal {
        Decimal::new(self.produit.centimes, 2) * Decimal::from(self.quantite)
    }
}

/// Générateur pseudo-aléatoire xorshift64* : graine fixe, mêmes commandes à
/// chaque exécution.
pub struct Hasard(u64);

impl Hasard {
    pub fn new(graine: u64) -> Self {
        Hasard(graine)
    }

    /// Un nombre de 0 à `n - 1`.
    pub fn sous(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) % n
    }
}

/// Une commande de 1 à 5 lignes, tirée au hasard dans le catalogue.
pub fn commande(hasard: &mut Hasard) -> Vec<Ligne> {
    let nombre = 1 + hasard.sous(5);
    (0..nombre)
        .map(|_| Ligne {
            produit: &CATALOGUE[hasard.sous(CATALOGUE.len() as u64) as usize],
            quantite: 1 + hasard.sous(3) as u32,
        })
        .collect()
}

/// Le chiffre d'affaires d'un ensemble de commandes, par catégorie.
#[derive(Default)]
pub struct Rapport {
    pub commandes: u64,
    pub par_categorie: BTreeMap<&'static str, Decimal>,
}

impl Rapport {
    /// Ajoute une commande au rapport.
    ///
    /// ```
    /// use noyau::{Ligne, Rapport, CATALOGUE};
    ///
    /// let mut rapport = Rapport::default();
    /// rapport.ajoute(&[Ligne { produit: &CATALOGUE[0], quantite: 3 }]);
    /// assert_eq!(rapport.total().to_string(), "30.30");
    /// ```
    pub fn ajoute(&mut self, commande: &[Ligne]) {
        self.commandes += 1;
        for ligne in commande {
            *self
                .par_categorie
                .entry(ligne.produit.categorie)
                .or_default() += ligne.montant();
        }
    }

    /// Le chiffre d'affaires total.
    pub fn total(&self) -> Decimal {
        self.par_categorie.values().sum()
    }

    /// Le rapport en JSON. Les montants sont des chaînes, pour rester exacts.
    #[cfg(feature = "json")]
    pub fn en_json(&self) -> String {
        let categories: serde_json::Map<String, serde_json::Value> = self
            .par_categorie
            .iter()
            .map(|(c, m)| (c.to_string(), m.to_string().into()))
            .collect();
        serde_json::json!({
            "commandes": self.commandes,
            "par_categorie": categories,
            "total": self.total().to_string(),
        })
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meme_graine_memes_commandes() {
        let (mut a, mut b) = (Hasard::new(7), Hasard::new(7));
        let total = |h: &mut Hasard| {
            let mut r = Rapport::default();
            for _ in 0..100 {
                r.ajoute(&commande(h));
            }
            r.total()
        };
        assert_eq!(total(&mut a), total(&mut b));
    }
}
