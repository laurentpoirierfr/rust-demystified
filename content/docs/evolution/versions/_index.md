---
title: "IV.5 De Rust 1.86 à Rust 1.100"
bookCollapseSection: true
weight: 5
---

# Chapitre IV.5 — De Rust 1.86 à Rust 1.100

Entre l'édition 2024 (Rust 1.85, février 2025) et le compilateur de ce livre
(Rust 1.100.1, novembre 2026), quinze versions sont parues, une toutes les
six semaines. Aucune n'a été une « grande version », et c'est le principe
(IV.1.2) : chacune apporte ce qui était prêt.

Plutôt que de recopier des notes de version, ce chapitre **mesure** :

- les sources de la bibliothèque standard portent, sur chaque élément
  stable, un attribut `#[stable(feature = "…", since = "1.NN.0")]` ; il
  suffit de les compter ;
- nightly, à qui l'on demande une fonctionnalité déjà stable par
  `#![feature(…)]`, répond depuis quelle version elle l'est ;
- les compilateurs de chaque version, installés par `rustup`, disent ce
  qu'ils acceptent.

## Le fil rouge : rattraper quinze versions

L'équipe de la boutique est restée sur Rust 1.85 depuis la migration en
2024. Qu'a-t-elle manqué, et qu'est-ce qui simplifierait son code ?

| Ce qu'on mesure | Résultat |
|---|---|
| fonctionnalités de la bibliothèque standard stabilisées, 1.86 à 1.100 | 183, de 4 (1.90) à 22 (1.91) par version |
| la version la plus fournie en éléments | 1.94 : 1 251, dont 1 206 intrinsèques SIMD |
| fonctionnalités du langage sondées, stabilisées depuis 1.86 | 15, dont le type `!` (1.100) |
| `temoins/nouveautes.rs` avec Rust 1.85 | 7 API absentes, 1 instable |

## Plan du chapitre

1. [Quinze versions mesurées](mesure/) : les stabilisations comptées dans
   les sources, et la chronologie du langage selon nightly.
2. [Le langage](langage/) : la remontée vers un trait parent, les gardes
   `if let`, le type `!`, chacun avec la version d'avant et celle d'après.
3. [La bibliothèque](bibliotheque/) : le cycle de vie d'une API, absente,
   instable puis stable, et l'API des allocateurs.
