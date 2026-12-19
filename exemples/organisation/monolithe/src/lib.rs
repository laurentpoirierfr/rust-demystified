//! La boutique en une crate : un module par fonctionnalité, et une API
//! publique choisie, réexportée à la racine.

pub mod api;
mod catalogue;
mod panier;

pub use catalogue::{Produit, Reference, ReferenceInvalide};
pub use panier::{Ligne, Panier};
