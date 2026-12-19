---
title: "VI.2 Expressions et contrôle de flux"
bookCollapseSection: true
weight: 2
---

# Chapitre VI.2 — Expressions et contrôle de flux

*Exercices du chapitre [II.2 Expressions et contrôle de flux](../../../langage/expressions/).*

Trois exercices sur ce qui rend une valeur : un `if` qui calcule des frais, un `match` qui choisit un transporteur, et un bloc étiqueté qui arrête une double boucle avec un résultat.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.2.1 Les frais de port](frais/) | `if` expression, point-virgule, E0308 |
| [VI.2.2 Le choix du transporteur](transporteur/) | `match` sur un tuple, intervalles, gardes |
| [VI.2.3 Le premier créneau libre](creneau/) | boucles imbriquées, `break` étiqueté avec une valeur |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi02_expressions.rs), et passent `cargo test`.
