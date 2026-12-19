---
title: "VI.6.2 L'état d'une commande"
weight: 2
---

# VI.6.2 L'état d'une commande

*Reprend le chapitre [II.6 Structures, énumérations et filtrage par motif](../../../../langage/enumerations/) · énumération à données, transitions, `matches!`, `if let`*

## L'énoncé

Écrire une énumération `Etat` (en attente, payée avec son montant, expédiée avec son numéro de suivi, livrée, annulée avec sa raison) et trois méthodes : `expedier(self, suivi: &str) -> Result<Etat, Etat>`, possible seulement depuis l'état payé ; `peut_annuler(&self) -> bool`, vrai tant que la commande n'est pas partie ; `suivi(&self) -> Option<&str>`.

## Les tests à faire passer

Ils sont dans [`src/vi06_enumerations/etat.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi06_enumerations/etat.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::Etat;

    #[test]
    fn payee_puis_expediee() {
        let etat = Etat::Payee {
            montant_centimes: 3490,
        }
        .expedier("LP123FR")
        .expect("payée");
        assert_eq!(etat.suivi(), Some("LP123FR"));
        assert!(!etat.peut_annuler());
    }

    #[test]
    fn on_n_expedie_pas_une_commande_impayee() {
        assert_eq!(Etat::EnAttente.expedier("LP123FR"), Err(Etat::EnAttente));
        let annulee = Etat::Annulee {
            raison: "rupture".into(),
        };
        assert!(annulee.expedier("LP123FR").is_err());
    }

    #[test]
    fn annulation() {
        assert!(Etat::EnAttente.peut_annuler());
        assert!(
            Etat::Payee {
                montant_centimes: 1
            }
            .peut_annuler()
        );
        assert!(!Etat::Livree.peut_annuler());
    }
}
```

{{% details title="Un indice" %}}
`expedier` prend `self` par valeur : l'état ancien est consommé. Dans le bras `autre => Err(autre)`, on rend l'état inchangé à l'appelant.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Chaque état porte les données qui n'existent que dans cet état.
#[derive(Debug, PartialEq)]
pub enum Etat {
    EnAttente,
    Payee { montant_centimes: u64 },
    Expediee { suivi: String },
    Livree,
    Annulee { raison: String },
}

impl Etat {
    /// Seule une commande payée s'expédie ; sinon l'état est rendu intact.
    pub fn expedier(self, suivi: &str) -> Result<Etat, Etat> {
        match self {
            Etat::Payee { .. } => Ok(Etat::Expediee {
                suivi: suivi.to_string(),
            }),
            autre => Err(autre),
        }
    }

    /// Une commande s'annule tant qu'elle n'est pas partie.
    pub fn peut_annuler(&self) -> bool {
        matches!(self, Etat::EnAttente | Etat::Payee { .. })
    }

    /// Le numéro de suivi, s'il existe dans cet état.
    pub fn suivi(&self) -> Option<&str> {
        if let Etat::Expediee { suivi } = self {
            Some(suivi)
        } else {
            None
        }
    }
}
```

Un numéro de suivi n'existe que dans `Expediee` : impossible d'avoir une commande en attente avec un suivi, ou expédiée sans. Une structure avec des champs `Option` et un drapeau aurait permis toutes ces combinaisons. `expedier` consomme l'état et rend le nouveau, ou rend l'ancien en `Err` : l'appelant ne perd jamais sa commande. `matches!` dit en une ligne quels états autorisent l'annulation ; ajouter un état plus tard obligera à revoir chaque `match` exhaustif, mais pas ce `matches!`, qui a un cas par défaut : c'est le compromis à connaître.

Sortie du script [`demo.sh`](../montants/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi06_enumerations::etat::
   test vi06_enumerations::etat::tests::annulation ... ok
   test vi06_enumerations::etat::tests::on_n_expedie_pas_une_commande_impayee ... ok
   test vi06_enumerations::etat::tests::payee_puis_expediee ... ok
   test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
