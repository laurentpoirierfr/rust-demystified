---
title: "II.2.1 Tout est expression"
weight: 1
---

# II.2.1 Tout est expression

## Expressions et instructions

Une **expression** produit une valeur : `3490`, `prix * quantite`,
`frais_de_port(…)`. Une **instruction** (*statement*) fait quelque chose sans
produire de valeur : `let frais = 490;` en est une. En Rust, les seules
instructions sont les déclarations (`let`, `fn`, `struct`…) et les
expressions suivies d'un point-virgule. Tout le reste est expression.

Un **bloc** `{ … }` est une expression : sa valeur est celle de sa dernière
expression, écrite **sans** point-virgule.

```rust
let prix_ttc = {
    let ht = 2908;
    let tva = ht * 20 / 100;
    ht + tva // pas de point-virgule : c'est la valeur du bloc
};
```

Les variables `ht` et `tva` n'existent que dans le bloc : le calcul
intermédiaire ne déborde pas sur le reste de la fonction.

Le corps d'une fonction est un bloc comme un autre. Sa dernière expression
est la valeur rendue, sans `return` :

```rust
pub fn euros(centimes: u32) -> String {
    format!("{},{:02} €", centimes / 100, centimes % 100)
}
```

`return` reste utile pour sortir **avant** la fin, comme dans la grille des
frais de port de la [page suivante](../filtrage/).

## `if` rend une valeur

Rust n'a pas d'opérateur ternaire `condition ? a : b` : `if` en tient lieu.

```rust
let livraison = if matches!(destination, Destination::France) {
    "48 h"
} else {
    "5 jours"
};
```

`livraison` est immuable, et elle est forcément initialisée : il n'y a pas
de chemin où elle resterait sans valeur. Pour cela, les deux branches doivent
avoir le même type. Le script [`demo.sh`](demo.sh) fait compiler un `if` qui
ne le respecte pas. Sortie : [`resultats.txt`](resultats.txt).

```text
-- rustc --edition 2024 refus/branches.rs
error[E0308]: `if` and `else` have incompatible types
 --> refus/branches.rs:5:49
  |
5 |     let frais = if montant >= 5000 { 0 } else { "4,90 €" };
  |                                      -          ^^^^^^^^ expected integer, found `&str`
  |                                      |
  |                                      expected because of this
```

Un `if` sans `else` vaut `()`, le type unité : il ne peut servir qu'à faire
quelque chose, pas à calculer une valeur.

## Le point-virgule qui change tout

Ajouter un point-virgule à la fin d'une expression en fait une instruction :
sa valeur est jetée, et le bloc rend `()`. C'est l'erreur la plus fréquente
des débuts en Rust :

```text
-- rustc --edition 2024 refus/point_virgule.rs
error[E0308]: mismatched types
 --> refus/point_virgule.rs:3:34
  |
3 | fn frais_france(grammes: u32) -> u32 {
  |    ------------                  ^^^ expected `u32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
4 |     if grammes <= 500 { 490 } else { 690 };
  |                                           - help: remove this semicolon to return this value
```

Le compilateur trouve l'erreur et propose la correction : retirer le
point-virgule. L'erreur ne passe pas : une fonction déclarée `-> u32` qui
rendrait `()` est refusée, là où un langage plus permissif rendrait une
valeur par défaut ou `undefined`.

> [!TIP]
> Une règle simple pour lire du Rust : la dernière ligne d'un bloc sans
> point-virgule est sa valeur. Avec un point-virgule, le bloc ne rend rien.
