//! VI.21.2 : les événements d'une commande, avec une étiquette interne.

use serde::{Deserialize, Serialize};

/// Un événement du journal : `{"type": "expediee", "suivi": "LP123FR"}`.
/// Un type inconnu, ajouté plus tard par un autre service, ne fait pas
/// échouer la lecture.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Evenement {
    CommandeCreee,
    PaiementRecu {
        montant_centimes: u64,
    },
    Expediee {
        suivi: String,
    },
    #[serde(other)]
    Inconnu,
}

/// Les événements connus d'un journal, un objet JSON par ligne.
pub fn lire_journal(texte: &str) -> Result<Vec<Evenement>, serde_json::Error> {
    texte
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(serde_json::from_str)
        .filter(|e| !matches!(e, Ok(Evenement::Inconnu)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn etiquette_interne() {
        let e = Evenement::PaiementRecu {
            montant_centimes: 3490,
        };
        assert_eq!(
            serde_json::to_string(&e).unwrap(),
            r#"{"type":"paiement_recu","montant_centimes":3490}"#
        );
        assert_eq!(
            serde_json::to_string(&Evenement::CommandeCreee).unwrap(),
            r#"{"type":"commande_creee"}"#
        );
    }

    #[test]
    fn un_type_inconnu_est_ignore() {
        let journal = r#"
            {"type": "commande_creee"}
            {"type": "paiement_recu", "montant_centimes": 3490}
            {"type": "avis_depose", "note": 5}
            {"type": "expediee", "suivi": "LP123FR"}
        "#;
        let evenements = lire_journal(journal).unwrap();
        assert_eq!(evenements.len(), 3);
        assert_eq!(
            evenements[2],
            Evenement::Expediee {
                suivi: "LP123FR".into()
            }
        );
    }

    #[test]
    fn un_type_connu_mal_forme_reste_une_erreur() {
        assert!(lire_journal(r#"{"type": "expediee"}"#).is_err());
    }
}
