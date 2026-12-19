---
title: "VI.10 Les closures et les itérateurs"
bookCollapseSection: true
weight: 10
---

# Chapitre VI.10 — Les closures et les itérateurs

*Exercices du chapitre [II.10 Les closures et les itérateurs](../../../langage/iterateurs/).*

Trois exercices sur les itérateurs : une chaîne d'adaptateurs qui remplace une boucle, la paresse qui évite des appels inutiles, et un itérateur à soi qui reçoit tous les adaptateurs en implémentant une seule méthode.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.10.1 Le chiffre d'affaires d'une catégorie](chaine/) | `filter`, `map`, `sum`, `collect` |
| [VI.10.2 Le premier produit disponible](paresse/) | paresse, `find`, closure en paramètre |
| [VI.10.3 Les créneaux de livraison](propre/) | `impl Iterator`, `type Item`, `next` |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi10_iterateurs.rs), et passent `cargo test`.
