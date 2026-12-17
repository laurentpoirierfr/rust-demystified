---
title: "IV.5.2 Le langage"
weight: 2
---

# IV.5.2 Le langage

## La remontée vers un trait parent (1.86)

`trait Produit: Debug` dit que tout produit est affichable. Pourtant, jusqu'à
Rust 1.85, un `&dyn Produit` ne pouvait pas être passé là où l'on attend un
`&dyn Debug` : la table de méthodes d'un objet trait ne savait pas désigner
celle de son trait parent
([`temoins/remontee.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/remontee.rs)).
Sortie du script [`demo.sh`](../mesure/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. le langage
-- rustc +1.85.0 --edition 2021 temoins/remontee.rs
error[E0658]: cannot cast `dyn Produit` to `dyn Debug`, trait upcasting coercion is experimental
  --> temoins/remontee.rs:24:17
   |
24 |     journaliser(p);
   |                 ^
…
-- rustc +1.86.0 --edition 2021 temoins/remontee.rs
-- ./prog
prix : 3490
journal : Moulin
```

Il fallait ajouter à `Produit` une méthode `fn comme_debug(&self) -> &dyn
Debug` et l'implémenter partout. Le ticket #65991 date de 2019. C'est une
fonctionnalité de version : le fichier est compilé en édition 2021.

## Les gardes `if let` (1.95)

Un bras de `match` peut avoir une garde, `if condition`. Depuis Rust 1.95,
la garde peut aussi être un motif, `if let`, et même une chaîne de `let`
(IV.4.3)
([`temoins/gardes.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/gardes.rs)) :

```rust
        Some(c) if let Some(taux) = c.strip_prefix("SOLDES") && let Ok(t) = taux.parse::<u32>() => t,
```

```text
-- rustc +1.94.0 --edition 2024 temoins/gardes.rs
error[E0658]: `if let` guards are experimental
…
  = note: see issue #51114 <https://github.com/rust-lang/rust/issues/51114> for more information
…
-- rustc +1.95.0 --edition 2024 temoins/gardes.rs
-- ./prog
20 0 5 0
```

Si la garde échoue (`SOLDESXX` ne se convertit pas), le `match` passe au
bras suivant, au lieu de forcer un `if` imbriqué dans le bras. Le ticket
#51114 date de 2018, comme celui des `let` chaînés, stabilisés avant elles et
sur lesquels elles s'appuient.

## Le type `!` (1.100)

`!` est le type des expressions qui ne produisent jamais de valeur : `panic!`,
`loop {}`, `return`. Il existait depuis Rust 1.0 en type de retour de
fonction, mais ne pouvait pas s'écrire ailleurs : ni comme paramètre de type,
ni comme type associé. On utilisait à la place `std::convert::Infallible`,
une énumération vide. Depuis Rust 1.100, `!` est un type comme les autres
([`temoins/jamais.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/jamais.rs)) :

```rust
impl FromStr for Reference {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        Ok(Reference(s.trim().to_uppercase()))
    }
}
```

```rust
    // Le motif est irréfutable : l'erreur de type `!` n'a aucune valeur.
    let Ok(r) = "caf-0042 ".parse::<Reference>();
```

```text
-- rustc +1.99.0 --edition 2024 temoins/jamais.rs
error[E0658]: the `!` type is experimental
 --> temoins/jamais.rs:9:16
  |
9 |     type Err = !;
  |                ^
  |
  = note: see issue #35121 <https://github.com/rust-lang/rust/issues/35121> for more information
…
-- rustc +stable --edition 2024 temoins/jamais.rs
-- ./prog
Reference("CAF-0042") : 8
```

Une conversion qui ne peut pas échouer le dit dans son type, et
`let Ok(r) = …` est accepté sans `else` : le compilateur sait que `Err` ne
peut pas arriver, puisqu'aucune valeur de type `!` n'existe. Le ticket
#35121 a été ouvert en 2016 : dix ans de débats, notamment sur la
**retombée** (le type qu'on donne à une expression divergente quand rien ne
le fixe), réglée en partie par l'édition 2024.
