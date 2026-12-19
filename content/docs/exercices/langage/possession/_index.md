---
title: "VI.3 La possession"
bookCollapseSection: true
weight: 3
---

# Chapitre VI.3 — La possession

*Exercices du chapitre [II.3 La possession](../../../langage/possession/).*

Trois exercices sur le propriétaire unique : choisir entre prendre et emprunter, entre copier et cloner, et confier la libération d'un stock réservé à `Drop`.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.3.1 La commande confirmée puis archivée](envoi/) | déplacement, E0382, emprunt |
| [VI.3.2 Copier ou cloner](copie/) | `Copy`, `Clone`, `derive` |
| [VI.3.3 La réservation qui se rend seule](reservation/) | `Drop`, `self` consommé, panique |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi03_possession.rs), et passent `cargo test`.
