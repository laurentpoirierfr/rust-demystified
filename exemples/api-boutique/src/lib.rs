//! Chapitre V.3 : une API web complète. Le catalogue de la boutique :
//! un contrat OpenAPI tiré du code, une validation qui rassemble toutes les
//! erreurs, des réponses d'erreur au format RFC 9457.

pub mod domaine;
pub mod erreurs;
pub mod routes;

pub use routes::{Catalogue, app};
