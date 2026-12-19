---
title: "VI.4 Les emprunts"
bookCollapseSection: true
weight: 4
---

# Chapitre VI.4 — Les emprunts

*Exercices du chapitre [II.4 Les emprunts](../../../langage/emprunts/).*

Trois exercices sur la règle des emprunts : plusieurs lecteurs ou un seul écrivain. Modifier un panier qu'on parcourt, rendre une référence vers une ligne, et tenir deux écritures à la fois dans un même tableau.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.4.1 Un cadeau dans le panier](cadeau/) | `&` et `&mut`, E0502 |
| [VI.4.2 La ligne la plus chère](reference/) | référence rendue, `iter_mut` |
| [VI.4.3 Le transfert entre entrepôts](transfert/) | E0499, `get_disjoint_mut` |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi04_emprunts.rs), et passent `cargo test`.
