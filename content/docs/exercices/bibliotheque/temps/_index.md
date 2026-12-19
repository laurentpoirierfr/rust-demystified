---
title: "VI.20 Le temps"
bookCollapseSection: true
weight: 20
---

# Chapitre VI.20 — Le temps

*Exercices du chapitre [III.3 Le temps](../../../bibliotheque/temps/).*

Trois exercices sur le temps : un panier réservé quinze minutes, mesuré sur la bonne horloge, le délai de rétractation compté en jours civils, et la nuit où 2 h 30 n'existe pas.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.20.1 Le panier réservé quinze minutes](expiration/) | `Instant`, `Duration`, E0277, horloge injectée |
| [VI.20.2 Le délai de rétractation](retractation/) | `civil::Date`, `ToSpan`, jours ouvrés |
| [VI.20.3 La nuit du changement d'heure](ete/) | `Zoned`, heure inexistante, `1.day()` et `24.hours()` |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi20_temps.rs), et passent `cargo test`.
