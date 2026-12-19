---
title: "VI.14 La programmation asynchrone"
bookCollapseSection: true
weight: 14
---

# Chapitre VI.14 — La programmation asynchrone

*Exercices du chapitre [II.14 La programmation asynchrone](../../../langage/asynchrone/).*

Trois exercices avec tokio, dans un temps simulé qui rend les durées exactes : attendre trois services ensemble, abandonner un paiement trop lent, et limiter le nombre de requêtes envoyées à un fournisseur.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.14.1 La fiche produit en un temps](ensemble/) | `async fn`, `tokio::join!`, temps simulé |
| [VI.14.2 Le paiement trop lent](delai/) | `timeout`, `?` sur un résultat imbriqué |
| [VI.14.3 Trois requêtes à la fois](limite/) | `JoinSet`, `Semaphore`, futur non `Send` |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi14_asynchrone.rs), et passent `cargo test`.
