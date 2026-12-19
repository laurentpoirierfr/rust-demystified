---
title: "VI.1 Variables, mutabilité et types"
bookCollapseSection: true
weight: 1
---

# Chapitre VI.1 — Variables, mutabilité et types

*Exercices du chapitre [II.1 Variables, mutabilité et types](../../../langage/variables/).*

Trois exercices sur les liaisons et les nombres : convertir sans tronquer, compter sans déborder, et masquer une variable pour changer son type.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.1.1 La quantité venue de l'entrepôt](quantite/) | `TryFrom`, `as` |
| [VI.1.2 Le total qui déborde](total/) | `checked_mul`, `checked_sub`, `saturating_sub` |
| [VI.1.3 Nettoyer une saisie](saisie/) | masquage, `let`, `mut`, E0384 |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi01_variables.rs), et passent `cargo test`.
