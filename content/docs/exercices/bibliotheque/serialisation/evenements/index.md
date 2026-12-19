---
title: "VI.21.2 Le journal des événements"
weight: 2
---

# VI.21.2 Le journal des événements

*Reprend le chapitre [III.4 La sérialisation](../../../../bibliotheque/serialisation/) · `tag`, `#[serde(other)]`, JSON par ligne*

## L'énoncé

Le journal d'une commande contient un objet JSON par ligne, avec un champ `type` : `commande_creee`, `paiement_recu` (avec un montant), `expediee` (avec un numéro de suivi). Écrire l'énumération `Evenement` et `lire_journal(texte) -> Result<Vec<Evenement>, _>`, qui ignore les types inconnus, ajoutés plus tard par d'autres services, mais échoue sur un type connu mal formé.

## Les tests à faire passer

Ils sont dans [`src/vi21_serialisation/evenements.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi21_serialisation/evenements.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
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
```

{{% details title="Un indice" %}}
`#[serde(tag = "type", rename_all = "snake_case")]` lit l'étiquette dans l'objet. Une variante unité marquée `#[serde(other)]` reçoit tout type inconnu.
{{% /details %}}

{{% details title="La solution" %}}
```rust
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
```

L'étiquette interne place le type parmi les champs de l'objet, le format le plus courant des événements. La variante `Inconnu` rend le lecteur tolérant aux évolutions : l'événement `avis_depose`, ajouté par un autre service, est lu puis filtré au lieu de faire échouer tout le journal. Un `expediee` sans numéro de suivi reste une erreur : le type est connu, la donnée est fausse. `collect` sur des `Result` s'arrête à la première erreur, comme dans l'exercice VI.7.3.

Sortie du script [`demo.sh`](../webhook/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi21_serialisation::evenements::
   test vi21_serialisation::evenements::tests::etiquette_interne ... ok
   test vi21_serialisation::evenements::tests::un_type_connu_mal_forme_reste_une_erreur ... ok
   test vi21_serialisation::evenements::tests::un_type_inconnu_est_ignore ... ok
   test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
