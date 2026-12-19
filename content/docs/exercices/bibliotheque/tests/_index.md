---
title: "VI.25 Les tests"
bookCollapseSection: true
weight: 25
---

# Chapitre VI.25 — Les tests

*Exercices du chapitre [III.8 Les tests](../../../bibliotheque/tests/).*

Trois exercices sur la façon de tester : une table de cas pour les frais de port, des propriétés vérifiées par proptest pour la répartition d'une remise, et une doublure pour tester l'envoi des e-mails sans en envoyer.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.25.1 Les frais de port](table/) | table de cas, bornes, message d'échec |
| [VI.25.2 La remise répartie](proprietes/) | proptest, propriétés, valeurs extrêmes |
| [VI.25.3 Les e-mails de confirmation](doublure/) | trait injecté, doublure de test, panne simulée |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi25_tests.rs), et passent `cargo test`.
