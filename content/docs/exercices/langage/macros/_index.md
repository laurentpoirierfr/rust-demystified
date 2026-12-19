---
title: "VI.16 Les macros"
bookCollapseSection: true
weight: 16
---

# Chapitre VI.16 — Les macros

*Exercices du chapitre [II.16 Les macros](../../../langage/macros/).*

Trois exercices avec `macro_rules!` : un catalogue écrit comme une table, des types d'unités générés à l'identique, et une règle qui cite sa condition dans son message d'erreur, avec l'hygiène qui protège l'appelant.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.16.1 Le catalogue en table](catalogue/) | `macro_rules!`, répétition, `#[macro_export]` |
| [VI.16.2 Les types d'unités](unites/) | `$nom:ident`, génération de types |
| [VI.16.3 La règle qui se cite](regle/) | `stringify!`, `concat!`, hygiène, E0425 |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi16_macros.rs), et passent `cargo test`.
