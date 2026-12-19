---
title: "VI.15.2 La façade de la boutique"
weight: 2
---

# VI.15.2 La façade de la boutique

*Reprend le chapitre [II.15 Les modules et la visibilité](../../../../langage/modules/) · `pub use`, `pub(super)`, modules privés*

## L'énoncé

Écrire un module `boutique` avec deux sous-modules privés : `catalogue` (une fonction de prix interne, `Produit` et `chercher`) et `panier` (`Panier` avec `ajouter` et `total_centimes`, qui utilisent la fonction de prix interne). Les appelants n'utilisent que `boutique::chercher`, `boutique::Produit` et `boutique::Panier`.

## Les tests à faire passer

Ils sont dans [`src/vi15_modules/facade.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi15_modules/facade.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::boutique::{self, Panier};

    #[test]
    fn par_la_facade() {
        assert_eq!(
            boutique::chercher("CAF-0042").map(|p| p.prix_centimes),
            Some(3490)
        );
        let mut panier = Panier::default();
        assert!(panier.ajouter("CAF-0042") && panier.ajouter("THE-0007"));
        assert!(!panier.ajouter("XXX-0000"));
        assert_eq!(panier.total_centimes(), 8080);
    }
}
```

{{% details title="Un indice" %}}
La fonction de prix doit être visible depuis `panier`, frère de `catalogue`, mais pas hors de `boutique` : `pub(super)`. La façade se fait avec `pub use catalogue::{…}`.
{{% /details %}}

{{% details title="La solution" %}}
```rust
pub mod boutique {
    mod catalogue {
        /// `pub(super)` : visible dans `boutique` et ses sous-modules, pas au-delà.
        pub(super) fn prix_catalogue(reference: &str) -> Option<u64> {
            match reference {
                "CAF-0042" => Some(3490),
                "THE-0007" => Some(4590),
                _ => None,
            }
        }

        #[derive(Debug, PartialEq)]
        pub struct Produit {
            pub reference: String,
            pub prix_centimes: u64,
        }

        pub fn chercher(reference: &str) -> Option<Produit> {
            Some(Produit {
                reference: reference.into(),
                prix_centimes: prix_catalogue(reference)?,
            })
        }
    }

    mod panier {
        use super::catalogue::prix_catalogue;

        #[derive(Default)]
        pub struct Panier {
            references: Vec<String>,
        }

        impl Panier {
            pub fn ajouter(&mut self, reference: &str) -> bool {
                let connu = prix_catalogue(reference).is_some();
                if connu {
                    self.references.push(reference.into());
                }
                connu
            }

            pub fn total_centimes(&self) -> u64 {
                self.references
                    .iter()
                    .filter_map(|r| prix_catalogue(r))
                    .sum()
            }
        }
    }

    // La façade : ce que les appelants voient, à un seul niveau.
    pub use catalogue::{Produit, chercher};
    pub use panier::Panier;
}
```

`catalogue` et `panier` sont privés : un appelant ne peut pas écrire `boutique::catalogue::chercher`, et l'organisation interne peut changer sans le casser. `pub use` réexporte les noms utiles au niveau de `boutique`, comme le fait la racine d'une bibliothèque (`lib.rs`) au chapitre II.15. `pub(super)` rend `prix_catalogue` visible dans le module parent, donc aussi dans son autre sous-module `panier`, et nulle part ailleurs : c'est un détail d'implémentation partagé, pas une API.

Sortie du script [`demo.sh`](../encapsulation/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi15_modules::facade::
   test vi15_modules::facade::tests::par_la_facade ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
