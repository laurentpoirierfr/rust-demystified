//! VI.24.1 : un refus de paiement, en événement structuré.

use tracing::{info, warn};

/// Journalise l'issue d'un paiement, avec des champs plutôt qu'une phrase.
pub fn journaliser_paiement(numero_commande: u32, montant_centimes: u64, refus: Option<&str>) {
    match refus {
        None => info!(numero_commande, montant_centimes, "paiement accepté"),
        Some(raison) => warn!(numero_commande, montant_centimes, raison, "paiement refusé"),
    }
}

#[cfg(test)]
mod tests {
    use super::journaliser_paiement;
    use crate::vi24_traces::capture::{en_json, en_texte};

    #[test]
    fn en_texte_pour_les_humains() {
        let texte = en_texte(|| journaliser_paiement(1042, 3490, Some("fonds insuffisants")));
        assert_eq!(
            texte.trim_end(),
            " WARN exercices::vi24_traces::evenements: paiement refusé numero_commande=1042 \
             montant_centimes=3490 raison=\"fonds insuffisants\""
        );
    }

    #[test]
    fn en_json_pour_les_machines() {
        let lignes = en_json(|| {
            journaliser_paiement(1041, 890, None);
            journaliser_paiement(1042, 3490, Some("fonds insuffisants"));
        });
        let refus: Vec<_> = lignes.iter().filter(|l| l["level"] == "WARN").collect();
        assert_eq!(refus.len(), 1);
        // Les champs sont typés : un nombre reste un nombre.
        assert_eq!(refus[0]["fields"]["numero_commande"], 1042);
        assert_eq!(refus[0]["fields"]["raison"], "fonds insuffisants");
    }
}
