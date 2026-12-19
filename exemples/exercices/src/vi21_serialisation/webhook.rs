//! VI.21.1 : la notification du prestataire de paiement, en JSON.

use serde::{Deserialize, Serialize};

/// Ce que le prestataire envoie : des noms en camelCase, un champ
/// facultatif, et rien d'autre.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Notification {
    pub numero_commande: u32,
    pub montant_centimes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_refus: Option<String>,
}

pub fn lire(json: &str) -> Result<Notification, serde_json::Error> {
    serde_json::from_str(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aller_et_retour() {
        let n = lire(r#"{"numeroCommande": 1042, "montantCentimes": 3490}"#).unwrap();
        assert_eq!(
            n,
            Notification {
                numero_commande: 1042,
                montant_centimes: 3490,
                code_refus: None
            }
        );
        // Le champ absent n'est pas écrit en `null`.
        assert_eq!(
            serde_json::to_string(&n).unwrap(),
            r#"{"numeroCommande":1042,"montantCentimes":3490}"#
        );
    }

    #[test]
    fn les_erreurs_disent_ou() {
        let faute = "{\n  \"numeroCommande\": 1042,\n  \"montant_centimes\": 3490\n}";
        let e = lire(faute).unwrap_err();
        assert_eq!((e.line(), e.column()), (3, 20));
        assert!(
            e.to_string()
                .starts_with("unknown field `montant_centimes`, expected one of")
        );
        let e = lire(r#"{"numeroCommande": 1042}"#).unwrap_err();
        assert_eq!(
            e.to_string(),
            "missing field `montantCentimes` at line 1 column 24"
        );
    }
}
