---
title: "IV.4.2 La capture des durées de vie"
weight: 2
---

# IV.4.2 La capture des durées de vie

## Ce qu'un `impl Trait` emprunte

Une fonction qui rend `impl Iterator<Item = u32>` cache le type exact de son
résultat (chapitre II.10). Mais ce type caché peut **emprunter** les
arguments : l'appelant doit savoir combien de temps. La règle, jusqu'en 2021 :
le type caché ne capture que les paramètres de **type**, pas les durées de
vie, sauf si on les ajoute à la main (`+ '_`)
([`temoins/impl_capture.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/impl_capture.rs)) :

```rust
fn cheres(prix: &[u32], seuil: u32) -> impl Iterator<Item = u32> {
    prix.iter().copied().filter(move |&p| p > seuil)
}
```

Sortie du script [`demo.sh`](../edition/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. la capture des durées de vie
-- rustc +stable --edition 2021 temoins/impl_capture.rs
error[E0700]: hidden type for `impl Iterator<Item = u32>` captures lifetime that does not appear in bounds
 --> temoins/impl_capture.rs:3:5
…
  = note: hidden type `Filter<Copied<Iter<'_, u32>>, {closure@...}>` captures lifetime `'_`
…
-- rustc +stable --edition 2024 temoins/impl_capture.rs
-- ./prog
[3490, 4900]
```

En 2021, il fallait écrire `impl Iterator<Item = u32> + '_`, une incantation
que chaque débutant rencontrait. En 2024, `impl Trait` en position de retour
capture **toutes** les durées de vie en paramètre : c'est presque toujours
ce qu'on veut, et c'était déjà la règle des `async fn` et des `impl Trait`
dans les traits.

## Capturer trop

La nouvelle règle a un revers : un `impl Trait` qui n'emprunte rien en
réalité est supposé emprunter quand même. Ici, la closure ne garde que la
**longueur** du tableau, pas une référence
([`temoins/sur_capture.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/sur_capture.rs)) :

```text
-- rustc +stable --edition 2021 temoins/sur_capture.rs
-- ./prog
2 au moment de l'appel
-- rustc +stable --edition 2024 temoins/sur_capture.rs
error[E0502]: cannot borrow `prix` as mutable because it is also borrowed as immutable
  --> temoins/sur_capture.rs:10:5
…
note: this call may capture more lifetimes than intended, because Rust 2024 has adjusted the `impl Trait` lifetime capture rules
…
help: use the precise capturing `use<...>` syntax to make the captures explicit
   |
 2 | fn compteur(prix: &[u32]) -> impl Fn() -> usize + use<> {
   |                                                 +++++++
```

Accepté en 2021, refusé en 2024 : le compilateur suppose que `combien`
emprunte `prix`, et refuse donc `prix.push`. Le message explique le
changement de règle et propose la correction : `use<>` (Rust 1.82), qui
dit exactement ce que le type caché capture, ici rien.

```text
-- rustc +stable --edition 2024 temoins/sur_capture_precise.rs
-- ./prog
2 au moment de l'appel
```

`cargo fix --edition` ajoute lui-même `use<…>` là où la nouvelle règle
changerait le sens, si bien que la migration ne casse rien. On a échangé une
annotation fréquente (`+ '_`) contre une annotation rare (`use<>`).
