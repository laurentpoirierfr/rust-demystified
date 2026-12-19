---
title: "VI.13 La concurrence"
bookCollapseSection: true
weight: 13
---

# Chapitre VI.13 — La concurrence

*Exercices du chapitre [II.13 La concurrence](../../../langage/concurrence/).*

Trois exercices sur les fils d'exécution : partager des emprunts avec `thread::scope`, disputer le dernier moulin sous un verrou, et faire circuler des colis par un canal.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.13.1 Le total en parallèle](portees/) | `thread::scope`, E0521, `chunks` |
| [VI.13.2 Le dernier moulin](dernier/) | `Arc<Mutex<_>>`, section critique |
| [VI.13.3 Les colis par canal](canaux/) | `mpsc`, émetteurs clonés, fermeture |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi13_concurrence.rs), et passent `cargo test`.
