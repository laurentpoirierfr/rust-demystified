---
title: "VI.15.1 Le prix toujours valide"
weight: 1
---

# VI.15.1 Le prix toujours valide

*Reprend le chapitre [II.15 Les modules et la visibilité](../../../../langage/modules/) · champ privé, E0451, constructeur*

## L'énoncé

Un prix de vente est compris entre 0,01 € et 10 000 €. Si le champ était public, n'importe quel code pourrait écrire un prix nul. Privé, il est protégé :

```text
-- rustc --edition 2024 refus/vi15_encapsulation.rs
error[E0451]: field `centimes` of struct `Prix` is private
  --> refus/vi15_encapsulation.rs:19:33
   |
19 |     let gratuit = tarif::Prix { centimes: 0 };
   |                                 ^^^^^^^^ private field
```

Écrire le module `tarif` avec `Prix`, son constructeur `new(centimes) -> Option<Prix>`, l'accesseur `centimes(self)`, et `remise(self, pourcent) -> Prix`, qui ne descend jamais sous un centime, même pour une remise de 250 %.

## Les tests à faire passer

Ils sont dans [`src/vi15_modules/encapsulation.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi15_modules/encapsulation.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::tarif::Prix;

    #[test]
    fn seuls_les_prix_valides() {
        assert_eq!(Prix::new(3490).map(Prix::centimes), Some(3490));
        assert_eq!(Prix::new(0), None);
        assert_eq!(Prix::new(Prix::MAX_CENTIMES + 1), None);
    }

    #[test]
    fn la_remise_garde_l_invariant() {
        let p = Prix::new(3490).unwrap();
        assert_eq!(p.remise(20).centimes(), 2792);
        assert_eq!(p.remise(100).centimes(), 1);
        assert_eq!(p.remise(250).centimes(), 1);
    }
}
```

{{% details title="Un indice" %}}
Hors du module `tarif`, personne ne peut écrire `Prix { centimes: … }`. Dedans, chaque méthode qui crée un `Prix` doit respecter elle-même l'invariant.
{{% /details %}}

{{% details title="La solution" %}}
```rust
pub mod tarif {
    /// Un prix de vente, entre 0,01 € et 10 000 €. Le champ est privé :
    /// hors de ce module, un `Prix` ne s'obtient que par `Prix::new`.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Prix {
        centimes: u64,
    }

    impl Prix {
        pub const MAX_CENTIMES: u64 = 1_000_000;

        pub fn new(centimes: u64) -> Option<Prix> {
            (1..=Self::MAX_CENTIMES)
                .contains(&centimes)
                .then_some(Prix { centimes })
        }

        pub fn centimes(self) -> u64 {
            self.centimes
        }

        /// Une remise ne descend jamais sous un centime.
        pub fn remise(self, pourcent: u64) -> Prix {
            let centimes = self.centimes - self.centimes * pourcent.min(100) / 100;
            Prix {
                centimes: centimes.max(1),
            }
        }
    }
}
```

La visibilité en Rust est celle du module : le champ privé n'est accessible que dans `tarif`. Un `Prix` venu d'ailleurs a donc forcément passé `new`, ou une méthode du module, comme `remise`, qui borne le pourcentage et le résultat. L'invariant est vérifié en un seul endroit, et une fonction qui reçoit un `Prix` n'a pas à se demander s'il est nul. Ajouter un champ plus tard ne cassera aucun appelant : aucun ne construisait la structure à la main.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi15_modules::encapsulation::
   test vi15_modules::encapsulation::tests::la_remise_garde_l_invariant ... ok
   test vi15_modules::encapsulation::tests::seuls_les_prix_valides ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
