//! Chapitre III.4 : la commande en JSON.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// Un montant exact, en centimes ; écrit en JSON comme une chaîne "34.90".
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Centimes(pub u64);

impl fmt::Display for Centimes {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Serialize for Centimes {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Centimes {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_str(VisiteurCentimes)
    }
}

/// Lit une chaîne "34.90" sans la copier.
struct VisiteurCentimes;

impl serde::de::Visitor<'_> for VisiteurCentimes {
    type Value = Centimes;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("un montant en chaîne, comme \"34.90\"")
    }

    fn visit_str<E: serde::de::Error>(self, texte: &str) -> Result<Centimes, E> {
        let invalide = || E::custom(format!("montant invalide : {texte:?}"));
        let (euros, cents) = texte.split_once('.').unwrap_or((texte, "00"));
        if cents.len() != 2 {
            return Err(invalide());
        }
        let euros: u64 = euros.parse().map_err(|_| invalide())?;
        let cents: u64 = cents.parse().map_err(|_| invalide())?;
        Ok(Centimes(euros * 100 + cents))
    }
}

/// Comment le client a payé : une énumération avec des données.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Paiement {
    Carte { derniers_chiffres: String },
    Virement { iban: String },
    BonAchat { code: String, montant: Centimes },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Ligne {
    pub reference: String,
    pub quantite: u32,
    pub prix_unitaire: Centimes,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Commande {
    #[serde(rename = "id")]
    pub numero: u64,
    pub client: String,
    pub lignes: Vec<Ligne>,
    pub paiement: Paiement,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_promo: Option<String>,
    #[serde(default)]
    pub cadeau: bool,
}

impl Commande {
    pub fn total(&self) -> Centimes {
        Centimes(
            self.lignes
                .iter()
                .map(|l| l.prix_unitaire.0 * l.quantite as u64)
                .sum(),
        )
    }
}

/// Une commande d'exemple.
pub fn exemple() -> Commande {
    Commande {
        numero: 1042,
        client: "Alice Martin".into(),
        lignes: vec![
            Ligne {
                reference: "REF-1".into(),
                quantite: 1,
                prix_unitaire: Centimes(3490),
            },
            Ligne {
                reference: "REF-2".into(),
                quantite: 10,
                prix_unitaire: Centimes(20),
            },
        ],
        paiement: Paiement::Carte {
            derniers_chiffres: "9012".into(),
        },
        code_promo: None,
        cadeau: false,
    }
}
