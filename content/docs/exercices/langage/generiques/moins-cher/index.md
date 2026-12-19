---
title: "VI.9.1 Le plus petit, pour tout type"
weight: 1
---

# VI.9.1 Le plus petit, pour tout type

*Reprend le chapitre [II.9 Les génériques](../../../../langage/generiques/) · fonction générique, E0369, `PartialOrd`*

## L'énoncé

Une fonction qui rend le plus petit élément d'une tranche, pour des prix, des notes ou des noms. Sans contrainte sur `T`, elle ne compile pas :

```text
-- rustc --edition 2024 refus/vi09_moins_cher.rs
error[E0369]: binary operation `<` cannot be applied to type `&T`
 --> refus/vi09_moins_cher.rs:5:14
  |
5 |         if v < min {
  |            - ^ --- &T
  |            |
  |            &T
  |
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
2 | fn le_plus_petit<T: std::cmp::PartialOrd>(valeurs: &[T]) -> Option<&T> {
  |                   ++++++++++++++++++++++
```

Écrire `le_plus_petit<T>(valeurs: &[T]) -> Option<&T>`, qui rend le premier des plus petits éléments, pour des entiers, des flottants et des chaînes.

## Les tests à faire passer

Ils sont dans [`src/vi09_generiques/moins_cher.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi09_generiques/moins_cher.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::le_plus_petit;

    #[test]
    fn des_centimes_des_flottants_du_texte() {
        assert_eq!(le_plus_petit(&[3490_u64, 890, 4590]), Some(&890));
        assert_eq!(le_plus_petit(&[2.5_f64, 0.5, 1.0]), Some(&0.5));
        assert_eq!(le_plus_petit(&["thé", "café", "moulin"]), Some(&"café"));
        assert_eq!(le_plus_petit::<u64>(&[]), None);
    }
}
```

{{% details title="Un indice" %}}
Le compilateur propose la contrainte. Pourquoi `PartialOrd` et pas `Ord` ? Penser aux flottants.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Le plus petit élément d'une tranche ; le premier en cas d'égalité.
pub fn le_plus_petit<T: PartialOrd>(valeurs: &[T]) -> Option<&T> {
    let mut iter = valeurs.iter();
    let mut min = iter.next()?;
    for v in iter {
        if v < min {
            min = v;
        }
    }
    Some(min)
}
```

`T: PartialOrd` demande seulement de quoi écrire `<` : c'est tout ce que la fonction utilise, et elle accepte alors les flottants, qui ne sont pas `Ord` à cause de `NaN`. Le compilateur produit une version par type utilisé (monomorphisation) : `le_plus_petit::<u64>` est aussi rapide qu'une fonction écrite pour les `u64`. La fonction rend `Option<&T>` : une référence vers l'élément, sans exiger `Clone` ; et `None` pour une tranche vide, au lieu de paniquer.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi09_generiques::moins_cher::
   test vi09_generiques::moins_cher::tests::des_centimes_des_flottants_du_texte ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
