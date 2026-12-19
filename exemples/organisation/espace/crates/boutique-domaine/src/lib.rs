//! Le domaine de la boutique : le catalogue et le panier. Aucune dépendance
//! au web, à la base de données ni à l'exécuteur async.

mod catalogue;
mod panier;

pub use catalogue::{Produit, Reference, ReferenceInvalide};
pub use panier::{Ligne, Panier};
