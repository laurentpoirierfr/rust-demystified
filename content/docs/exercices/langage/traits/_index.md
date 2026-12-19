---
title: "VI.8 Les traits"
bookCollapseSection: true
weight: 8
---

# Chapitre VI.8 — Les traits

*Exercices du chapitre [II.8 Les traits](../../../langage/traits/).*

Trois exercices sur les traits : un contrat avec des méthodes par défaut, un choix de format à l'exécution derrière `dyn`, et les traits standards qui rendent un type agréable à utiliser.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.8.1 Les moyens de paiement](paiement/) | trait, méthodes par défaut |
| [VI.8.2 Le reçu, en texte ou en CSV](recu/) | `dyn Trait`, E0038, `&mut dyn Write` |
| [VI.8.3 Un produit bien élevé](standard/) | `derive`, `Display`, `Ord`, `Hash`, `From` |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi08_traits.rs), et passent `cargo test`.
