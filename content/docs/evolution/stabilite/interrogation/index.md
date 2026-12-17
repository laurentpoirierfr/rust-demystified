---
title: "IV.1.3 L'opérateur ?"
weight: 3
---

# IV.1.3 L'opérateur `?`

## Avant : `try!`

Rust 1.0 propageait les erreurs avec une macro, `try!`, qui fait un `match`
et un `return` (chapitre II.7). Deux appels imbriqués se lisent de
l'intérieur vers l'extérieur
([`temoins/essai.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/essai.rs)) :

```rust
    try!(try!(File::open(chemin)).read_to_string(&mut texte));
```

L'opérateur `?` fait la même chose, en suffixe, et se lit de gauche à droite
([`temoins/interrogation.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/interrogation.rs)) :

```rust
    File::open(chemin)?.read_to_string(&mut texte)?;
```

## Le parcours d'une fonctionnalité

`?` a suivi le chemin de la page précédente : une RFC (la 243, en 2014), une
implémentation sur nightly derrière la porte `question_mark` en 2016, un
an de discussions, puis la stabilisation, pour Rust 1.13. Les deux
compilateurs voisins, sur le même fichier. Sortie du script
[`demo.sh`](../promesse/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 3. l'opérateur ?
-- rustc 1.12.0 (3191fbae9 2016-09-23)
-- rustc +1.12.0 temoins/interrogation.rs
error: the `?` operator is not stable (see issue #31436)
 --> temoins/interrogation.rs:7:5
  |
7 |     File::open(chemin)?.read_to_string(&mut texte)?;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
…
(code de sortie : 101)
-- rustc 1.13.0 (2c6933acc 2016-11-07)
-- rustc +1.13.0 temoins/interrogation.rs
-- ./prog
836 octets lus
```

Six semaines séparent le refus de l'acceptation. Le message de 1.12 renvoie
au ticket de suivi (#31436), où se lit toute la discussion. Le format des
messages a déjà changé depuis la page 1 : il a pris sa forme actuelle en
Rust 1.12. Le code de sortie 101, celui d'une panique, est devenu 1 depuis.

## Pourquoi il a fallu une édition

`?` a ensuite été étendu : à `Option` (Rust 1.22), puis à tout type qui
implémente `Try`. `try!` devenait inutile, et l'équipe voulait le mot `try`
pour les blocs `try` de la page précédente. Mais rendre `try` réservé aurait
cassé tout code qui l'utilisait comme nom, et la macro elle-même : la
promesse l'interdit.

D'où l'idée d'**édition** : un réglage par crate (`edition = "2018"` dans
`Cargo.toml`), que chaque crate choisit quand elle veut, et qui peut changer
ce que la promesse interdit de changer autrement, comme réserver un mot :

```text
-- rustc +stable --edition 2015 temoins/essai.rs
warning: use of deprecated macro `try`: use the `?` operator instead
 --> temoins/essai.rs:7:5
…
-- ./prog
erreur : No such file or directory (os error 2)
-- rustc +stable --edition 2018 temoins/essai.rs
error: use of deprecated `try` macro
 --> temoins/essai.rs:7:5
…
  = note: in the 2018 edition `try` is a reserved keyword, and the `try!()` macro is deprecated
help: you can use the `?` operator instead
…
help: alternatively, you can still access the deprecated `try!()` macro using the "raw identifier" syntax
  |
7 |     r#try!(try!(File::open(chemin)).read_to_string(&mut texte));
  |     ++
```

Le même compilateur, le même fichier : en édition 2015, un avertissement,
et le programme fonctionne ; en édition 2018, `try` est un mot réservé. Le
compilateur propose deux corrections : passer à `?`, ou écrire `r#try!`, un
**identifiant brut** qui permet d'utiliser un mot réservé comme nom, pour
appeler une crate de 2015 qui exporterait une fonction `try`.

Le point essentiel : les crates de toutes les éditions se compilent ensemble,
dans le même programme. Une crate en 2015 peut dépendre d'une crate en 2024,
et inversement. L'écosystème ne se coupe jamais en deux, comme Python l'a
été entre Python 2 et Python 3 pendant dix ans. Le chapitre suivant ouvre
l'édition 2018.

## Ce qu'il faut retenir du chapitre

- **La stabilité sans stagnation** : un programme de mai 2015 compile avec
  Rust 1.100 sans modification. crater vérifie chaque version contre toutes
  les crates publiées.
- **Ce que la promesse permet** : corriger la sûreté, ajouter ou durcir des
  lints (`overflowing_literals`, avertissement en 2015, erreur aujourd'hui).
- **Un train toutes les six semaines** : nightly, beta, stable ; 42,1 jours
  par version en moyenne, de 1.0 à 1.100.
- **Les fonctionnalités instables restent sur nightly**, derrière
  `#![feature]`, refusé par le compilateur stable (E0554), jusqu'à leur
  stabilisation.
- **`?`** : refusé par 1.12, accepté par 1.13 ; il remplace `try!`.
- **Les éditions** changent ce que la promesse interdit (réserver `try`),
  crate par crate, sans couper l'écosystème : toutes les éditions se
  compilent ensemble.
