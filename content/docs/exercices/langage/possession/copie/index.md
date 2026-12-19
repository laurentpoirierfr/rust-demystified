---
title: "VI.3.2 Copier ou cloner"
weight: 2
---

# VI.3.2 Copier ou cloner

*Reprend le chapitre [II.3 La possession](../../../../langage/possession/) · `Copy`, `Clone`, `derive`*

## L'énoncé

Écrire un type `Centimes(u32)` qui se copie, une `Fiche { nom: String, prix: Centimes }` qui se clone, et `fiche_soldee(fiche: &Fiche, pourcent: u32) -> Fiche` qui rend une nouvelle fiche au prix remisé, sans toucher à l'originale.

## Les tests à faire passer

Ils sont dans [`src/vi03_possession/copie.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi03_possession/copie.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn est_copy<T: Copy>() {}

    #[test]
    fn centimes_se_copie() {
        est_copy::<Centimes>();
        let prix = Centimes(3490);
        let autre = prix; // une copie : `prix` reste utilisable
        assert_eq!(prix, autre);
    }

    #[test]
    fn la_fiche_originale_ne_change_pas() {
        let fiche = Fiche {
            nom: "Moulin à café".into(),
            prix: Centimes(3490),
        };
        let soldee = fiche_soldee(&fiche, 20);
        assert_eq!(soldee.prix, Centimes(2792));
        assert_eq!(fiche.prix, Centimes(3490));
        assert_eq!(soldee.nom, fiche.nom);
    }
}
```

{{% details title="Un indice" %}}
`#[derive(Clone, Copy)]` n'est accepté que si tous les champs sont `Copy` : c'est vrai pour un `u32`, pas pour une `String`.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Un montant : quatre octets, sans rien sur le tas. Le copier ne coûte rien.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Centimes(pub u32);

/// Une fiche produit : son nom est sur le tas. La dupliquer est explicite.
#[derive(Clone, Debug, PartialEq)]
pub struct Fiche {
    pub nom: String,
    pub prix: Centimes,
}

/// Une nouvelle fiche, au prix remisé ; l'originale ne change pas.
pub fn fiche_soldee(fiche: &Fiche, pourcent: u32) -> Fiche {
    let mut soldee = fiche.clone();
    soldee.prix = Centimes(fiche.prix.0 - fiche.prix.0 * pourcent / 100);
    soldee
}
```

`Centimes` dérive `Copy` : l'affecter ou le passer à une fonction copie ses quatre octets, et l'original reste utilisable. `Fiche` ne peut pas être `Copy` (son nom est sur le tas) : `Clone` la duplique, mais seulement quand on écrit `.clone()`, là où le coût se voit. La fonction `est_copy::<T: Copy>()` des tests ne fait rien à l'exécution : elle échoue à la compilation si quelqu'un retire `Copy` de `Centimes`.

Sortie du script [`demo.sh`](../envoi/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi03_possession::copie::
   test vi03_possession::copie::tests::centimes_se_copie ... ok
   test vi03_possession::copie::tests::la_fiche_originale_ne_change_pas ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
