---
title: "VI.26 Tour d'horizon"
bookCollapseSection: true
weight: 26
---

# Chapitre VI.26 — Tour d'horizon

*Exercices du chapitre [III.9 Tour d'horizon](../../../bibliotheque/horizon/).*

Trois exercices avec des crates du tour d'horizon : les options d'un outil d'import décrites par clap, les numéros de commande retrouvés par regex dans les messages des clients, et des commandes de test reproductibles avec rand, totalisées par rayon.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.26.1 L'outil d'import des tarifs](ligne-de-commande/) | clap `derive`, `ValueEnum`, `try_parse_from` |
| [VI.26.2 Les numéros dans les messages](motifs/) | `Regex`, groupes nommés, `LazyLock`, `replace_all` |
| [VI.26.3 Des commandes de test, en parallèle](parallele/) | `StdRng`, graine, `par_iter` |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi26_horizon.rs), et passent `cargo test`.
