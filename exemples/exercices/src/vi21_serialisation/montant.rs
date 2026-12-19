//! VI.21.3 : un prix qui arrive en nombre ou en texte.

use serde::{Deserialize, Deserializer};

/// Une ligne du catalogue d'un fournisseur, qui écrit ses prix tantôt
/// en centimes (`3490`), tantôt en euros (`"34,90"` ou `"34.90"`).
#[derive(Debug, PartialEq, Deserialize)]
pub struct Article {
    pub reference: String,
    #[serde(rename = "prix", deserialize_with = "centimes")]
    pub prix_centimes: u64,
}

/// Les deux formes acceptées ; `untagged` essaie l'une puis l'autre.
#[derive(Deserialize)]
#[serde(untagged)]
enum Prix {
    Centimes(u64),
    Texte(String),
}

fn centimes<'de, D: Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
    match Prix::deserialize(d)? {
        Prix::Centimes(c) => Ok(c),
        Prix::Texte(t) => {
            let illisible = || serde::de::Error::custom(format!("prix illisible : {t:?}"));
            let (euros, cts) = t.as_str().split_once([',', '.']).ok_or_else(illisible)?;
            if cts.len() != 2 {
                return Err(illisible());
            }
            let euros: u64 = euros.parse().map_err(|_| illisible())?;
            let cts: u64 = cts.parse().map_err(|_| illisible())?;
            Ok(euros * 100 + cts)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Article;

    #[test]
    fn trois_ecritures_un_prix() {
        let articles: Vec<Article> = serde_json::from_str(
            r#"[{"reference": "CAF-0042", "prix": 3490},
                {"reference": "CAF-0043", "prix": "34,90"},
                {"reference": "CAF-0044", "prix": "34.90"}]"#,
        )
        .unwrap();
        assert!(articles.iter().all(|a| a.prix_centimes == 3490));
    }

    #[test]
    fn un_prix_illisible() {
        let e = serde_json::from_str::<Article>(r#"{"reference": "CAF-0042", "prix": "34,9"}"#)
            .unwrap_err();
        assert_eq!(
            e.to_string(),
            "prix illisible : \"34,9\" at line 1 column 41"
        );
    }
}
