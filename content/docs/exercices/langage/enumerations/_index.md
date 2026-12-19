---
title: "VI.6 Structures, énumérations et filtrage par motif"
bookCollapseSection: true
weight: 6
---

# Chapitre VI.6 — Structures, énumérations et filtrage par motif

*Exercices du chapitre [II.6 Structures, énumérations et filtrage par motif](../../../langage/enumerations/).*

Trois exercices sur la modélisation : des types distincts pour des nombres qui n'ont pas le même sens, un état de commande où les états impossibles ne s'écrivent pas, et un filtrage qui lit un code promo.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.6.1 Centimes et quantités](montants/) | types enveloppes, `Display`, E0308 |
| [VI.6.2 L'état d'une commande](etat/) | énumération à données, transitions, `matches!`, `if let` |
| [VI.6.3 Le code promo](promo/) | `let … else`, `@`, motifs alternatifs |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi06_enumerations.rs), et passent `cargo test`.
