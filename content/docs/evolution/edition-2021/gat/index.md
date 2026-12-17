---
title: "IV.3.3 let else et les types associés génériques"
weight: 3
---

# IV.3.3 `let else` et les types associés génériques

Rust 1.65 (novembre 2022) a stabilisé deux fonctionnalités discutées depuis
des années : l'une petite et très utilisée, l'autre profonde et attendue
depuis 2016.

## `let else` : extraire ou sortir

Extraire une valeur d'un motif, et sortir de la fonction sinon. Sans `let
else`, il fallait un `match` ou un `if let` qui décale tout le reste de la
fonction d'un niveau
([`temoins/sinon.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/sinon.rs)) :

```rust
fn quantite(ligne: &str) -> u32 {
    let Some((_, n)) = ligne.split_once('×') else {
        return 1;
    };
    let Ok(n) = n.trim().parse() else {
        return 0;
    };
    n
}
```

Le bloc `else` doit **diverger** : `return`, `break`, `continue` ou
`panic!`. Le compilateur le vérifie ; après l'instruction, `n` est
disponible. Sortie du script [`demo.sh`](../edition/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. let else et les types associés génériques
-- rustc +1.64.0 --edition 2021 temoins/sinon.rs
error[E0658]: `let...else` statements are unstable
 --> temoins/sinon.rs:3:5
…
-- rustc +1.65.0 --edition 2021 temoins/sinon.rs
-- ./prog
Moulin × 2           2
Filtres              1
Bouilloire × deux    0
```

C'est la « clause de garde » des autres langages, avec un motif : le `guard
let` de Swift, sans équivalent direct en Go.

## Les types associés génériques

Un type associé (chapitre II.8) peut désormais avoir ses propres paramètres
génériques, en particulier une **durée de vie**. Une source de données qui
prête des lots **empruntés à elle-même** devient exprimable dans un trait
([`temoins/gat.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/gat.rs)) :

```rust
trait Source {
    type Lot<'a>
    where
        Self: 'a;
    fn lot<'a>(&'a self, debut: usize) -> Self::Lot<'a>;
}
```

```rust
/// Générique sur toute source : le type du lot dépend de l'emprunt de `s`.
fn deux_lots<S: Source>(s: &S) -> (S::Lot<'_>, S::Lot<'_>) {
    (s.lot(0), s.lot(3))
}
```

```text
-- rustc +1.64.0 --edition 2021 temoins/gat.rs
error[E0658]: generic associated types are unstable
 --> temoins/gat.rs:3:5
…
   = note: see issue #44265 <https://github.com/rust-lang/rust/issues/44265> for more information
…
-- rustc +1.65.0 --edition 2021 temoins/gat.rs
-- ./prog
lots de trois jours : [12, 9, 15] puis [7, 20, 11]
```

Le ticket #44265 a été ouvert en 2017, la RFC en 2016 : six ans entre l'idée
et la stabilisation, parce qu'il fallait d'abord réécrire une partie du
solveur de traits. Le train n'attend pas, mais il ne presse pas non plus. Ce
sont les GAT qui permettent les `async fn` dans les traits (Rust 1.75,
chapitre IV.4), dont le futur emprunte `self`.

## Ce qu'il faut retenir du chapitre

- **L'édition 2021** (Rust 1.56) est petite : elle ne contient que ce qui
  change le sens du code existant.
- **`array.into_iter()`** : `Vec<&i32>` en 2018, `Vec<i32>` en 2021 ;
  `cargo fix` préserve l'ancien sens en écrivant `iter()`.
- **Les closures capturent des champs**, plus des variables entières : un
  emprunt refusé en 2018 est accepté en 2021.
- **`dyn` et `..=` deviennent obligatoires** ; `cargo fix --edition` les
  écrit.
- **Les génériques constants** : la bibliothèque standard s'en sert dès 1.47
  (fin de la limite des 32 éléments), tout le monde dès 1.51.
- **`let else` et les GAT** (Rust 1.65) : des fonctionnalités de version,
  disponibles dans toutes les éditions ; six ans pour les GAT.
