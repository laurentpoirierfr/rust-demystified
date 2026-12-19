---
title: "VI.21.1 La notification de paiement"
weight: 1
---

# VI.21.1 La notification de paiement

*Reprend le chapitre [III.4 La sérialisation](../../../../bibliotheque/serialisation/) · `rename_all`, `default`, `deny_unknown_fields`*

## L'énoncé

Le prestataire de paiement envoie `{"numeroCommande": 1042, "montantCentimes": 3490}`, avec un `codeRefus` facultatif. Écrire `Notification` avec des champs en `snake_case` côté Rust, qui refuse un champ inconnu, n'écrit pas `codeRefus` quand il est absent, et `lire(json)`.

## Les tests à faire passer

Ils sont dans [`src/vi21_serialisation/webhook.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi21_serialisation/webhook.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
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
```

{{% details title="Un indice" %}}
`#[serde(rename_all = "camelCase")]` traduit tous les noms. `#[serde(default)]` donne `None` à un champ absent ; `skip_serializing_if = "Option::is_none"` évite d'écrire `null`.
{{% /details %}}

{{% details title="La solution" %}}
```rust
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
```

Les noms Rust restent idiomatiques et le format JSON reste celui du prestataire : `rename_all` fait la traduction dans les deux sens. `deny_unknown_fields` transforme une faute de frappe (`montant_centimes` au lieu de `montantCentimes`) en erreur, au lieu d'un champ ignoré en silence et d'un champ obligatoire manquant ; serde_json dit où : ligne 3, colonne 20. Le choix inverse, accepter les champs inconnus, est le bon quand l'émetteur ajoute des champs sans prévenir : c'est un choix de contrat, à faire consciemment.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi21_serialisation::webhook::
   test vi21_serialisation::webhook::tests::aller_et_retour ... ok
   test vi21_serialisation::webhook::tests::les_erreurs_disent_ou ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
