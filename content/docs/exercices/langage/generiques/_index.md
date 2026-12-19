---
title: "VI.9 Les génériques"
bookCollapseSection: true
weight: 9
---

# Chapitre VI.9 — Les génériques

*Exercices du chapitre [II.9 Les génériques](../../../langage/generiques/).*

Trois exercices sur le code écrit une fois pour plusieurs types : une fonction générique et sa contrainte, une structure dont certaines méthodes demandent plus que d'autres, et un paramètre de type qui ne sert qu'au compilateur.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.9.1 Le plus petit, pour tout type](moins-cher/) | fonction générique, E0369, `PartialOrd` |
| [VI.9.2 Un dépôt générique](depot/) | `struct Depot<T>`, `impl<T: Display>`, constante associée |
| [VI.9.3 Des identifiants qu'on ne mélange pas](identifiants/) | `PhantomData`, implémentations à la main |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi09_generiques.rs), et passent `cargo test`.
