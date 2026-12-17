---
title: "III.4.1 La commande en JSON"
weight: 1
---

# III.4.1 La commande en JSON

## Dériver, puis régler

([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/serialisation/src/lib.rs))

```rust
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
```

Les **attributs** `#[serde(…)]` règlent la correspondance sans toucher au
code Rust :

| Attribut | Effet |
|---|---|
| `rename_all = "camelCase"` | `code_promo` s'écrit `codePromo` |
| `rename = "id"` | le champ `numero` s'appelle `id` en JSON |
| `default` | un champ absent prend sa valeur par défaut |
| `skip_serializing_if = "Option::is_none"` | un `None` n'est pas écrit du tout |
| `deny_unknown_fields` | un champ inconnu est une erreur |

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. la commande en JSON
-- cargo run --release --bin json
-- serde_json::to_string_pretty
{
  "id": 1042,
  "client": "Alice Martin",
  "lignes": [
    {
      "reference": "REF-1",
      "quantite": 1,
      "prixUnitaire": "34.90"
    },
    {
      "reference": "REF-2",
      "quantite": 10,
      "prixUnitaire": "0.20"
    }
  ],
  "paiement": {
    "type": "carte",
    "derniers_chiffres": "9012"
  },
  "cadeau": false
}
-- relue == commande : true ; total 36.90 €
-- to_string : 232 octets
```

Le code promo, absent, n'apparaît pas. Les montants sont des chaînes : on
verra pourquoi à la [page III.4.3](../montants/). Relue, la commande est
identique à l'originale.

## Des erreurs qui disent où

Le service de facturation reçoit des JSON écrits par d'autres équipes, en
d'autres langages. Chacun est lu en `Commande` :

```text
-- JSON envoyés par d'autres services
   champ facultatif absent  Ok : code_promo None, cadeau false
   champ inconnu            Err : unknown field `remise`, expected one of `id`, `client`, `lignes`, `paiement`, `codePromo`, `cadeau` at line 1 column 90
   champ manquant           Err : missing field `client` at line 1 column 65
   mauvais type             Err : invalid type: string "7", expected u64 at line 1 column 9
   montant en nombre        Err : invalid type: floating point `34.9`, expected un montant en chaîne, comme "34.90" at line 1 column 88
   paiement inconnu         Err : unknown variant `cheque`, expected one of `carte`, `virement`, `bon_achat` at line 1 column 64
```

Chaque erreur nomme le champ, ce qui était attendu, et la position. Le
**champ inconnu** est refusé par `deny_unknown_fields` : sans lui, serde
ignore les champs en trop, ce qui est le bon choix pour un client qui doit
tolérer les évolutions d'une API, et le mauvais pour un service qui doit
signaler une `remise` qu'il ne sait pas appliquer. En Go, `encoding/json`
ignore par défaut les champs inconnus, et met à zéro les champs absents,
sans erreur : un `client` manquant devient `""`.

## Un type qui n'est pas sérialisable

`serde_json::to_string` accepte tout `T: Serialize`. Un type sans `derive`
est refusé à la compilation, pas à l'exécution :

```text
-- cargo build --features refus --example sans_derive
error[E0277]: the trait bound `Commande: serde::Serialize` is not satisfied
    --> serialisation/refus/sans_derive.rs:8:42
     |
   8 |     println!("{}", serde_json::to_string(&c).unwrap());
     |                    --------------------- ^^ unsatisfied trait bound
     |                    |
     |                    required by a bound introduced by this call
…
     = note: for local types consider adding `#[derive(serde::Serialize)]` to your `Commande` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
```

La seconde note est un usage de l'écosystème : une crate qui définit des
types (`jiff`, `uuid`, `rust_decimal`) offre une fonctionnalité `serde`
optionnelle (chapitre II.15), qu'on active pour les sérialiser.
