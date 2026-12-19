---
title: "VI.1.1 La quantité venue de l'entrepôt"
weight: 1
---

# VI.1.1 La quantité venue de l'entrepôt

*Reprend le chapitre [II.1 Variables, mutabilité et types](../../../../langage/variables/) · `TryFrom`, `as`*

## L'énoncé

L'API de l'entrepôt envoie les quantités en `i64` ; la boutique les range en `u32`. Écrire `quantite_boutique(recue: i64) -> Result<u32, TryFromIntError>`, qui refuse une quantité négative ou trop grande au lieu de la tronquer.

## Les tests à faire passer

Ils sont dans [`src/vi01_variables/quantite.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi01_variables/quantite.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::quantite_boutique;

    #[test]
    fn une_quantite_ordinaire_passe() {
        assert_eq!(quantite_boutique(12), Ok(12));
        assert_eq!(quantite_boutique(0), Ok(0));
    }

    #[test]
    fn une_quantite_negative_est_refusee() {
        assert!(quantite_boutique(-1).is_err());
    }

    #[test]
    fn une_quantite_trop_grande_est_refusee() {
        // `as u32` donnerait 0 : 2^32 tronqué à ses 32 bits de poids faible.
        assert!(quantite_boutique(4_294_967_296).is_err());
        assert_eq!(quantite_boutique(4_294_967_295), Ok(u32::MAX));
    }
}
```

{{% details title="Un indice" %}}
La bibliothèque standard fournit déjà la conversion qui peut échouer : `u32::try_from`. Que donnerait `recue as u32` pour `-1`, et pour `4_294_967_296` ?
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::num::TryFromIntError;

/// Convertit la quantité reçue de l'entrepôt (un `i64` en JSON) en quantité
/// de la boutique (`u32`). Une valeur négative ou trop grande est refusée,
/// jamais tronquée.
pub fn quantite_boutique(recue: i64) -> Result<u32, TryFromIntError> {
    u32::try_from(recue)
}
```

Une ligne suffit : `u32::try_from` rend une erreur quand la valeur ne tient pas. Avec `as u32`, `-1` deviendrait 4 294 967 295 et 2³² deviendrait 0 : un stock énorme ou vide, sans aucun message. `as` entre entiers n'est sûr que vers un type plus grand, où `From` existe aussi et dit mieux l'intention.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi01_variables::quantite::
   test vi01_variables::quantite::tests::une_quantite_negative_est_refusee ... ok
   test vi01_variables::quantite::tests::une_quantite_ordinaire_passe ... ok
   test vi01_variables::quantite::tests::une_quantite_trop_grande_est_refusee ... ok
   test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
