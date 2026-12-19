---
title: "VI.15 Les modules et la visibilité"
bookCollapseSection: true
weight: 15
---

# Chapitre VI.15 — Les modules et la visibilité

*Exercices du chapitre [II.15 Les modules et la visibilité](../../../langage/modules/).*

Trois exercices sur ce qu'un module montre et ce qu'il cache : un champ privé qui protège un invariant, une façade qui expose un seul niveau, et un trait scellé que personne d'autre ne peut implémenter.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.15.1 Le prix toujours valide](encapsulation/) | champ privé, E0451, constructeur |
| [VI.15.2 La façade de la boutique](facade/) | `pub use`, `pub(super)`, modules privés |
| [VI.15.3 Le trait scellé](scelle/) | supertrait privé, E0603 |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi15_modules.rs), et passent `cargo test`.
