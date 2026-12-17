---
title: "IV.3.2 Les génériques constants"
weight: 2
---

# IV.3.2 Les génériques constants

## La limite des 32 éléments

Un tableau `[T; N]` est un type différent pour chaque `N`. Sans moyen
d'écrire « pour tout `N` », la bibliothèque standard implémentait ses traits
(`Debug`, `Clone`, `PartialEq`, `Default`…) par une macro, pour chaque
taille de 0 à 32. Au-delà, rien. Le stock de 33 jours
([`temoins/trente_trois.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/trente_trois.rs)),
avec les compilateurs d'août et d'octobre 2020. Sortie du script
[`demo.sh`](../edition/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 2. les génériques constants
-- rustc +1.46.0 temoins/trente_trois.rs
error[E0277]: arrays only have std trait implementations for lengths 0..=32
 --> temoins/trente_trois.rs:4:22
  |
4 |     println!("{:?}", stock_par_jour);
  |                      ^^^^^^^^^^^^^^ the trait `std::array::LengthAtMost32` is not implemented for `[u32; 33]`
…
-- rustc +1.47.0 temoins/trente_trois.rs
-- ./prog
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
```

Rust 1.47 a levé la limite en utilisant, **dans la bibliothèque standard**,
les génériques constants encore instables pour tout le monde : la
bibliothèque standard a le droit d'utiliser des fonctionnalités de nightly,
puisqu'elle est livrée avec le compilateur qui les comprend. Le message de
1.46 mentionne d'ailleurs un trait interne, `LengthAtMost32`, qui servait à
borner les tailles.

## Pour tout le monde : Rust 1.51

Les génériques constants ont été stabilisés pour tous dans Rust 1.51 (mars
2021), dans leur forme minimale : des entiers, des `bool` et des `char` comme
paramètres
([`temoins/constantes.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/constantes.rs)) :

```rust
struct Palette<const N: usize> {
    cartons: [u32; N],
}

impl<const N: usize> Palette<N> {
    fn poids(&self) -> u32 {
        self.cartons.iter().sum()
    }

    fn nombre(&self) -> usize {
        N // la constante est connue à la compilation
    }
}
```

```text
-- rustc +1.50.0 --edition 2018 temoins/constantes.rs
error[E0658]: const generics are unstable
 --> temoins/constantes.rs:3:22
  |
3 | struct Palette<const N: usize> {
  |                      ^
…
-- rustc +1.51.0 --edition 2018 temoins/constantes.rs
-- ./prog
2 cartons, 20 kg
4 cartons, 44 kg
```

Une palette de deux cartons et une de quatre sont deux types, mais une seule
implémentation, monomorphisée pour chaque taille (chapitre II.9). Le nombre
de cartons ne coûte rien à l'exécution : c'est une constante du type.

C'est une fonctionnalité de **version**, pas d'édition : le fichier est
compilé en édition 2018, avant même que 2021 existe. Les extensions (des
expressions dans les paramètres, comme `N + 1`, des types quelconques) sont
encore sur nightly ; elles prendront le train quand elles seront prêtes.
