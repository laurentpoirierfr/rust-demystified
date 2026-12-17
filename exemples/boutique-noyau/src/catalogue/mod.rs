//! Le catalogue : produits et prix.

mod produit;

pub use produit::Produit;

/// Un montant en centimes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Centimes(pub u32);

impl std::fmt::Display for Centimes {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{},{:02} €", self.0 / 100, self.0 % 100)
    }
}
