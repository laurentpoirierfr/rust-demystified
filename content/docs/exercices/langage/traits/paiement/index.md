---
title: "VI.8.1 Les moyens de paiement"
weight: 1
---

# VI.8.1 Les moyens de paiement

*Reprend le chapitre [II.8 Les traits](../../../../langage/traits/) · trait, méthodes par défaut*

## L'énoncé

Écrire un trait `MoyenPaiement` avec `nom(&self) -> String`, `frais_centimes(&self, montant) -> u64` (aucun par défaut) et `a_payer(&self, montant) -> u64` (le montant plus les frais, par défaut). L'implémenter pour la carte et le virement, sans frais, et pour le paiement en plusieurs fois, avec 1 % de frais par échéance au-delà de la première.

## Les tests à faire passer

Ils sont dans [`src/vi08_traits/paiement.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi08_traits/paiement.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sans_frais_par_defaut() {
        assert_eq!(Carte.a_payer(10_000), 10_000);
        assert_eq!(Virement.frais_centimes(10_000), 0);
    }

    #[test]
    fn en_quatre_fois() {
        let m = EnPlusieursFois { echeances: 4 };
        assert_eq!(m.nom(), "en 4 fois");
        assert_eq!(m.a_payer(10_000), 10_300);
    }
}
```

{{% details title="Un indice" %}}
Une méthode par défaut a un corps dans le trait. `a_payer` peut appeler `self.frais_centimes(…)` : c'est l'implémentation de chaque type qui sera appelée.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Ce que la caisse demande à un moyen de paiement.
pub trait MoyenPaiement {
    fn nom(&self) -> String;

    /// Les frais facturés au client ; aucun, sauf mention contraire.
    fn frais_centimes(&self, _montant_centimes: u64) -> u64 {
        0
    }

    /// Ce que le client paie au total.
    fn a_payer(&self, montant_centimes: u64) -> u64 {
        montant_centimes + self.frais_centimes(montant_centimes)
    }
}

pub struct Carte;
pub struct Virement;
/// Un paiement en plusieurs fois : 1 % de frais par échéance au-delà de la première.
pub struct EnPlusieursFois {
    pub echeances: u32,
}

impl MoyenPaiement for Carte {
    fn nom(&self) -> String {
        "carte".into()
    }
}

impl MoyenPaiement for Virement {
    fn nom(&self) -> String {
        "virement".into()
    }
}

impl MoyenPaiement for EnPlusieursFois {
    fn nom(&self) -> String {
        format!("en {} fois", self.echeances)
    }

    fn frais_centimes(&self, montant_centimes: u64) -> u64 {
        montant_centimes * (self.echeances.saturating_sub(1) as u64) / 100
    }
}
```

`Carte` et `Virement` n'écrivent que leur nom : ils héritent des frais nuls et du calcul de `a_payer`. `EnPlusieursFois` ne remplace que `frais_centimes`, et `a_payer`, écrite une fois dans le trait, utilise sa version. Le paramètre `_montant_centimes` de la méthode par défaut commence par `_` : il n'est pas utilisé, mais fait partie du contrat. `saturating_sub(1)` évite une panique pour un paiement en zéro fois.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi08_traits::paiement::
   test vi08_traits::paiement::tests::en_quatre_fois ... ok
   test vi08_traits::paiement::tests::sans_frais_par_defaut ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
