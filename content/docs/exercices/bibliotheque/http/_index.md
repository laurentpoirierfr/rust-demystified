---
title: "VI.23 HTTP"
bookCollapseSection: true
weight: 23
---

# Chapitre VI.23 — HTTP

*Exercices du chapitre [III.6 HTTP](../../../bibliotheque/http/).*

Trois exercices sur HTTP : une route axum avec ses erreurs typées, testée sans réseau, les statuts d'un corps JSON refusé, et la décision de réessayer, ou non, un appel au prestataire de paiement.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.23.1 La fiche produit](fiche/) | `Router`, `Path`, `State`, `IntoResponse` |
| [VI.23.2 Ajouter une ligne au panier](corps/) | extracteur `Json`, 415, 400, 422, 201 |
| [VI.23.3 Réessayer, ou pas](reessai/) | politique de nouvelles tentatives, idempotence, `Retry-After` |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi23_http.rs), et passent `cargo test`.
