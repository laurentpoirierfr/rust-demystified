//! Un produit du catalogue.

use super::Centimes;

/// Un produit. Le prix ne se modifie que par `changer_prix`, qui refuse un
/// prix nul.
#[derive(Debug, Clone, PartialEq)]
pub struct Produit {
    pub reference: String,
    pub nom: String,
    prix: Centimes,
    /// Visible dans toute la crate, pas au-dehors.
    pub(crate) prix_achat: Centimes,
}

impl Produit {
    /// Crée un produit.
    ///
    /// ```
    /// use noyau::prelude::*;
    /// let moulin = Produit::new("REF-1", "Moulin", Centimes(3490));
    /// assert_eq!(moulin.prix(), Centimes(3490));
    /// ```
    pub fn new(reference: &str, nom: &str, prix: Centimes) -> Self {
        Produit {
            reference: reference.to_string(),
            nom: nom.to_string(),
            prix,
            prix_achat: Centimes(prix.0 * 6 / 10),
        }
    }

    pub fn prix(&self) -> Centimes {
        self.prix
    }

    /// Change le prix, sauf s'il est nul.
    pub fn changer_prix(&mut self, prix: Centimes) -> Result<(), String> {
        if prix.0 == 0 {
            return Err(format!("{} : un prix nul est refusé", self.reference));
        }
        self.prix = prix;
        Ok(())
    }
}
