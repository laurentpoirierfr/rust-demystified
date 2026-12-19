---
title: "VI.7 La gestion des erreurs"
bookCollapseSection: true
weight: 7
---

# Chapitre VI.7 — La gestion des erreurs

*Exercices du chapitre [II.7 La gestion des erreurs](../../../langage/erreurs/).*

Trois exercices qui construisent l'import d'un fichier de commande : une erreur qui dit pourquoi, une propagation qui garde la cause, puis les mêmes erreurs écrites par thiserror.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.7.1 Un prix illisible](prix/) | énumération d'erreurs, `Display`, `Error`, `#[must_use]` |
| [VI.7.2 Propager sans perdre la cause](propagation/) | `?`, `From`, `source()` |
| [VI.7.3 Avec thiserror](avec-thiserror/) | `#[derive(Error)]`, `#[error]`, `#[source]` |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi07_erreurs.rs), et passent `cargo test`.
