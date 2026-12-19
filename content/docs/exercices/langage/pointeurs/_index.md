---
title: "VI.12 Les pointeurs intelligents"
bookCollapseSection: true
weight: 12
---

# Chapitre VI.12 — Les pointeurs intelligents

*Exercices du chapitre [II.12 Les pointeurs intelligents](../../../langage/pointeurs/).*

Trois exercices sur les pointeurs intelligents : `Box` pour un type récursif, `Rc<RefCell<_>>` pour un stock partagé entre deux paniers, et `Weak` pour un arbre de catégories qui ne fuit pas.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.12.1 Les règles de port offert](regles/) | `Box`, type récursif, E0072 |
| [VI.12.2 Un stock, deux paniers](partage/) | `Rc`, `RefCell`, `try_borrow_mut` |
| [VI.12.3 L'arbre des catégories](arbre/) | `Weak`, `upgrade`, comptes de références |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi12_pointeurs.rs), et passent `cargo test`.
