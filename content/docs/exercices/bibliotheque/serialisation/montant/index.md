---
title: "VI.21.3 Un prix, deux écritures"
weight: 3
---

# VI.21.3 Un prix, deux écritures

*Reprend le chapitre [III.4 La sérialisation](../../../../bibliotheque/serialisation/) · `deserialize_with`, `untagged`, `de::Error::custom`*

## L'énoncé

Un fournisseur écrit ses prix tantôt en centimes (`3490`), tantôt en euros (`"34,90"` ou `"34.90"`). Écrire `Article { reference, prix_centimes }`, dont le champ JSON s'appelle `prix`, qui accepte les trois écritures, et refuse `"34,9"` avec un message clair.

## Les tests à faire passer

Ils sont dans [`src/vi21_serialisation/montant.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi21_serialisation/montant.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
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
```

{{% details title="Un indice" %}}
Une énumération privée `#[serde(untagged)] enum Prix { Centimes(u64), Texte(String) }` lit l'une ou l'autre forme ; une fonction `deserialize_with` la convertit en centimes.
{{% /details %}}

{{% details title="La solution" %}}
```rust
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
```

`untagged` essaie chaque variante dans l'ordre : un nombre devient `Centimes`, une chaîne `Texte`. La fonction `centimes` fait ensuite la conversion, et `de::Error::custom` rend une erreur serde ordinaire, à laquelle serde_json ajoute la position. Le reste du programme ne voit que des centimes : la diversité du format s'arrête à la frontière. `Texte(String)` alloue ; `&str` éviterait la copie, mais échouerait sur une chaîne qui contient un échappement (`\u00e9`, `\"`), que serde_json doit recopier pour la décoder.

Sortie du script [`demo.sh`](../webhook/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi21_serialisation::montant::
   test vi21_serialisation::montant::tests::trois_ecritures_un_prix ... ok
   test vi21_serialisation::montant::tests::un_prix_illisible ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Les attributs `rename_all`, `default`, `skip_serializing_if` et `deny_unknown_fields` décrivent le format de l'autre sans toucher aux noms Rust ; une erreur serde_json dit la ligne et la colonne.
- `#[serde(tag = "type")]` donne le format habituel des événements, et `#[serde(other)]` lit un type inconnu au lieu d'échouer : le lecteur supporte les évolutions de l'émetteur.
- `deserialize_with` et une énumération `untagged` acceptent plusieurs écritures d'une même valeur, avec un message d'erreur à soi.
