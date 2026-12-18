---
title: "V.1 Rust idiomatique"
bookCollapseSection: true
weight: 1
---

# Chapitre V.1 — Rust idiomatique

Un programme Rust qui compile est déjà sûr en mémoire. Il n'est pas pour
autant **idiomatique** : écrit comme le reste de l'écosystème, et surtout
écrit pour que le compilateur vérifie le plus de choses possible. Les
parties I et II ont présenté le langage ; ce chapitre rassemble les
habitudes qui en tirent le meilleur parti, et une grille pour relire du
code.

L'idée commune est simple : **mettre les règles dans les types**. Une règle
écrite dans un commentaire ou vérifiée à l'exécution peut être oubliée ; une
règle écrite dans un type est vérifiée à chaque compilation, partout.

## Le fil rouge : les règles de la commande

La boutique a des règles : un prix ne s'additionne pas à une quantité, une
référence produit a un format, une commande n'est expédiée qu'une fois
payée, une livraison a une adresse. Où les mettre ?

| Ce qu'on mesure | Résultat |
|---|---|
| taille d'un nouveau type sur `u64` ou `String` | celle du type enveloppé (8 et 24 octets) |
| `prix + quantite` | refusé à la compilation (E0308) |
| `panier.expedier(…)` sur une commande non payée | refusé à la compilation (E0599) |
| anti-motifs signalés par `clippy` sur un programme de 50 lignes | 9, dont 7 corrigés par `cargo clippy --fix` |

## Plan du chapitre

1. [Des nouveaux types](types/) : envelopper une valeur pour lui donner un
   sens, la valider à la construction, et les conversions `From`, `TryFrom`,
   `AsRef`.
2. [L'état dans le type](etats/) : une commande dont les états sont des
   types, et le constructeur pour les objets à nombreuses options.
3. [La relecture](relecture/) : ce que `clippy` signale, ce qu'il corrige,
   ce qu'il laisse, et une grille de relecture.
