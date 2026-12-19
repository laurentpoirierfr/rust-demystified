//! VI.24.3 : le numéro de carte qui ne doit pas finir dans les journaux.

use std::fmt;

use tracing::{info, instrument};

/// Une valeur sensible : `Debug` ne l'affiche pas, et elle n'implémente pas `Display`.
pub struct Secret<T>(T);

impl<T> Secret<T> {
    pub fn new(valeur: T) -> Self {
        Secret(valeur)
    }

    pub fn exposer(&self) -> &T {
        &self.0
    }
}

impl<T> fmt::Debug for Secret<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(***)")
    }
}

#[derive(Debug)]
pub struct Paiement {
    pub numero_commande: u32,
    pub carte: Secret<String>,
}

/// `#[instrument]` journalise tous les arguments avec `Debug` : sans `Secret`,
/// le numéro de carte y serait.
#[instrument]
pub fn payer(paiement: &Paiement) -> bool {
    let carte = paiement.carte.exposer();
    let fin = &carte[carte.len().saturating_sub(4)..];
    info!(fin_de_carte = fin, "autorisation demandée");
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vi24_traces::capture::en_texte;

    #[test]
    fn la_carte_n_apparait_pas() {
        let p = Paiement {
            numero_commande: 1042,
            carte: Secret::new("4970101234567890".into()),
        };
        let texte = en_texte(|| {
            payer(&p);
        });
        assert!(texte.contains("carte: Secret(***)"));
        assert!(texte.contains("fin_de_carte=\"7890\""));
        assert!(!texte.contains("4970101234567890"));
    }
}
