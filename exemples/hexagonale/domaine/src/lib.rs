//! Le domaine de la commande : les règles, et les ports par lesquels il parle
//! au monde extérieur. Il ne connaît aucune technologie.

pub mod commande;
pub mod ports;

pub use commande::{Commande, ErreurCommande, Ligne, PasserCommande};
pub use ports::{Catalogue, Commandes, ErreurInfra, Notifications};
