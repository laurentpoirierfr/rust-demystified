//! Le noyau de la boutique : catalogue, panier, remises.
//!
//! ```
//! use noyau::prelude::*;
//!
//! let mut panier = Panier::new();
//! panier.ajouter(Produit::new("REF-1", "Moulin", Centimes(3490)), 2);
//! assert_eq!(panier.total(), Centimes(6980));
//! ```

pub mod catalogue;
pub mod panier;

mod tarifs; // privé : un détail d'implémentation

#[cfg(feature = "promotions")]
pub mod promotions;

/// Ce que la plupart des utilisateurs importent d'un coup.
pub mod prelude {
    pub use crate::catalogue::{Centimes, Produit};
    pub use crate::panier::Panier;
}
