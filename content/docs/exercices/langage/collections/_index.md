---
title: "VI.11 Les collections"
bookCollapseSection: true
weight: 11
---

# Chapitre VI.11 — Les collections

*Exercices du chapitre [II.11 Les collections](../../../langage/collections/).*

Trois exercices pour choisir la collection qui fait le travail : une table qui regroupe, un tas qui donne toujours le plus urgent, et des ensembles qui calculent ce qui manque.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.11.1 Les ventes par catégorie](regroupement/) | `HashMap`, `entry`, `BTreeMap` |
| [VI.11.2 Les commandes les plus urgentes](file/) | `BinaryHeap`, `Reverse`, ordre dérivé |
| [VI.11.3 Ce qui manque à l'entrepôt](ensembles/) | `BTreeSet`, différence, intersection |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi11_collections.rs), et passent `cargo test`.
