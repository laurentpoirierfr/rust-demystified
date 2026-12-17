---
title: "IV.1.1 La promesse de stabilité"
weight: 1
---

# IV.1.1 La promesse de stabilité

## Un programme de mai 2015

Un programme écrit pour Rust 1.0 : une table de stock, une fonction qui
réserve et rend un `Result`, un `match` sur chaque cas
([`temoins/stock.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/stock.rs)).
Le script le compile avec le compilateur de mai 2015, puis avec celui de
novembre 2026. Sortie du script [`demo.sh`](demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 1. la promesse de stabilité
-- rustc 1.0.0 (a59de37e9 2015-05-13) (built 2015-05-14)
-- rustc +1.0.0 temoins/stock.rs
-- ./prog
CAF-0042 : réservé, reste 0
refusé : CAF-0042 : 0 disponibles
refusé : référence THE-0001 inconnue
-- rustc 1.100.1 (20ddd0171 2026-11-25)
-- rustc +stable temoins/stock.rs
-- ./prog
CAF-0042 : réservé, reste 0
refusé : CAF-0042 : 0 disponibles
refusé : référence THE-0001 inconnue
```

Cent versions plus tard, le même fichier compile sans une modification et
sans un avertissement, et fait la même chose. C'est la règle depuis 1.0 :
une nouvelle version stable ne casse pas le code qui compilait avec la
précédente. Les équipes du langage la vérifient avant chaque version avec
**crater**, un outil qui compile et teste les crates publiées sur
crates.io, par centaines de milliers, avec l'ancien et le nouveau compilateur, et
liste les différences.

## Ce que la promesse permet de changer

La promesse a des exceptions, écrites dans la RFC 1122 : corriger un défaut
de sûreté, préciser l'inférence de types, ajouter des **lints**. Un
débordement de littéral, en 2015 et aujourd'hui :

```text
-- rustc +1.0.0 temoins/debord.rs
temoins/debord.rs:3:17: 3:20 warning: literal out of range for u8, #[warn(overflowing_literals)] on by default
temoins/debord.rs:3     let x: u8 = 256;
                                    ^~~
-- ./prog
0
-- rustc +stable temoins/debord.rs
error: literal out of range for `u8`
 --> temoins/debord.rs:3:17
  |
3 |     let x: u8 = 256;
  |                 ^^^
  |
  = note: the literal `256` does not fit into the type `u8` whose range is `0..=255`
  = note: `#[deny(overflowing_literals)]` on by default
```

En 2015, un avertissement, et le programme affiche `0`. Aujourd'hui, le lint
`overflowing_literals` est passé de `warn` à `deny` : le code est refusé. Un
programme qui compilait ne compile plus ; c'est permis, parce que ce code
était un défaut, et qu'un lint peut toujours être rétrogradé
(`#[allow(overflowing_literals)]`) par qui y tient vraiment. Les crates en
dépendance sont compilées avec `--cap-lints`, qui empêche les lints de les
faire échouer.

On voit aussi passer onze ans de messages d'erreur : le format de 2015, sur
une ligne, avec `^~~`, et celui d'aujourd'hui, avec le numéro de ligne dans
la marge et des notes qui expliquent. Le travail sur les diagnostics fait
partie des évolutions les plus visibles du compilateur.

> [!NOTE]
> La promesse porte sur le langage et la bibliothèque standard **stables**.
> Elle ne couvre ni les fonctionnalités de nightly ni les crates de
> l'écosystème, qui ont leurs propres versions (chapitre II.15).
