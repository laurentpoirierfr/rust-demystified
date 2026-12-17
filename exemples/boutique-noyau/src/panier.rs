//! Le panier.

use crate::catalogue::{Centimes, Produit};
use crate::tarifs;

/// Un panier : des produits et leurs quantités.
#[derive(Debug, Default)]
pub struct Panier {
    lignes: Vec<(Produit, u32)>,
}

impl Panier {
    pub fn new() -> Self {
        Panier::default()
    }

    pub fn ajouter(&mut self, produit: Produit, quantite: u32) {
        self.lignes.push((produit, quantite));
    }

    /// Le total, remise de quantité comprise.
    pub fn total(&self) -> Centimes {
        let brut: u32 = self.lignes.iter().map(|(p, q)| p.prix().0 * q).sum();
        let articles: u32 = self.lignes.iter().map(|(_, q)| q).sum();
        Centimes(brut - tarifs::remise_quantite(brut, articles))
    }

    /// La marge : utilise `prix_achat`, visible dans la crate seulement.
    pub fn marge(&self) -> Centimes {
        let achat: u32 = self.lignes.iter().map(|(p, q)| p.prix_achat.0 * q).sum();
        Centimes(self.total().0 - achat)
    }
}
