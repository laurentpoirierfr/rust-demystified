//! Adaptateurs en mémoire : pour les tests, les démonstrations et le
//! développement sans base.

use hexa_domaine::{Catalogue, Commande, Commandes, ErreurInfra, Notifications};
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Default)]
pub struct MemoireCatalogue(Mutex<HashMap<String, (u64, u32)>>);

impl MemoireCatalogue {
    pub fn avec(produits: &[(&str, u64, u32)]) -> Self {
        let c = MemoireCatalogue::default();
        for &(r, p, s) in produits {
            c.0.lock().unwrap().insert(r.to_string(), (p, s));
        }
        c
    }
}

impl Catalogue for MemoireCatalogue {
    async fn prix_et_stock(&self, reference: &str) -> Result<Option<(u64, u32)>, ErreurInfra> {
        Ok(self.0.lock().unwrap().get(reference).copied())
    }

    async fn reserver(&self, reference: &str, quantite: u32) -> Result<bool, ErreurInfra> {
        let mut produits = self.0.lock().unwrap();
        let Some((_, stock)) = produits.get_mut(reference) else {
            return Ok(false);
        };
        if cfg!(feature = "faux-naif") {
            // Le faux naïf : il retire sans vérifier.
            *stock = stock.saturating_sub(quantite);
            return Ok(true);
        }
        if *stock < quantite {
            return Ok(false);
        }
        *stock -= quantite;
        Ok(true)
    }

    async fn liberer(&self, reference: &str, quantite: u32) -> Result<(), ErreurInfra> {
        if let Some((_, stock)) = self.0.lock().unwrap().get_mut(reference) {
            *stock += quantite;
        }
        Ok(())
    }
}

#[derive(Default)]
pub struct MemoireCommandes {
    dernier: AtomicU64,
    pub enregistrees: Mutex<Vec<Commande>>,
}

impl Commandes for MemoireCommandes {
    async fn enregistrer(&self, commande: &Commande) -> Result<u64, ErreurInfra> {
        self.enregistrees.lock().unwrap().push(commande.clone());
        Ok(self.dernier.fetch_add(1, Ordering::SeqCst) + 1)
    }
}

/// Les messages qui seraient envoyés, gardés pour être lus.
#[derive(Default)]
pub struct JournalNotifications(pub Mutex<Vec<String>>);

impl Notifications for JournalNotifications {
    async fn confirmer(&self, client: &str, numero: u64, total: u64) -> Result<(), ErreurInfra> {
        self.0.lock().unwrap().push(format!(
            "à {client} : commande {numero} confirmée, {},{:02} €",
            total / 100,
            total % 100
        ));
        Ok(())
    }
}
