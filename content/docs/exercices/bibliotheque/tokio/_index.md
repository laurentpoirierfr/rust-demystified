---
title: "VI.22 Tokio"
bookCollapseSection: true
weight: 22
---

# Chapitre VI.22 — Tokio

*Exercices du chapitre [III.5 Tokio](../../../bibliotheque/tokio/).*

Trois exercices sur les outils de tokio : un stock tenu par une seule tâche, à qui l'on écrit, une remise diffusée à toutes les caisses, et un préparateur qui s'arrête sans couper un colis en deux.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.22.1 Le stock tenu par un acteur](acteur/) | `mpsc` borné, `oneshot`, poignée clonable |
| [VI.22.2 La remise du jour](diffusion/) | `watch`, `changed`, `borrow_and_update` |
| [VI.22.3 L'arrêt propre du préparateur](arret/) | `select!`, `biased`, délai de grâce |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi22_tokio.rs), et passent `cargo test`.
