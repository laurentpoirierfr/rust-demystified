//! Les ports : des traits que le domaine **définit** selon ses besoins, et que
//! les adaptateurs **implémentent**. La dépendance va de l'adaptateur vers le
//! domaine, jamais l'inverse.

use crate::Commande;
use std::future::Future;

/// Une panne technique, sans détail sur sa cause : le domaine n'a pas à
/// savoir si c'est une base, un réseau ou un disque.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErreurInfra(pub String);

/// Les produits, leur prix et leur stock.
pub trait Catalogue {
    /// Prix en centimes et stock disponible, ou `None` si le produit n'existe pas.
    fn prix_et_stock(
        &self,
        reference: &str,
    ) -> impl Future<Output = Result<Option<(u64, u32)>, ErreurInfra>> + Send;
    /// Retire `quantite` du stock si elle est disponible ; dit si c'est fait.
    fn reserver(
        &self,
        reference: &str,
        quantite: u32,
    ) -> impl Future<Output = Result<bool, ErreurInfra>> + Send;
    /// Rend au stock une quantité réservée.
    fn liberer(
        &self,
        reference: &str,
        quantite: u32,
    ) -> impl Future<Output = Result<(), ErreurInfra>> + Send;
}

/// Les commandes passées.
pub trait Commandes {
    /// Enregistre la commande et rend son numéro.
    fn enregistrer(
        &self,
        commande: &Commande,
    ) -> impl Future<Output = Result<u64, ErreurInfra>> + Send;
}

/// Les messages au client.
pub trait Notifications {
    fn confirmer(
        &self,
        client: &str,
        numero: u64,
        total_centimes: u64,
    ) -> impl Future<Output = Result<(), ErreurInfra>> + Send;
}
