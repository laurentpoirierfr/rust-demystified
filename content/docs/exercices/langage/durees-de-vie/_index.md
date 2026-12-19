---
title: "VI.5 Les durées de vie"
bookCollapseSection: true
weight: 5
---

# Chapitre VI.5 — Les durées de vie

*Exercices du chapitre [II.5 Les durées de vie](../../../langage/durees-de-vie/).*

Trois exercices sur ce que suit le compilateur : une référence qui ne doit pas survivre à sa donnée, une signature qui dit d'où vient la référence rendue, et une structure qui emprunte le texte qu'elle décrit.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.5.1 Le libellé qui ne survit pas](libelle/) | E0515, rendre par valeur |
| [VI.5.2 Deux descriptions, une référence](annotation/) | `'a`, E0106, élision |
| [VI.5.3 L'import sans copie](import/) | structure avec `'a`, `split`, `filter_map` |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi05_durees_de_vie.rs), et passent `cargo test`.
