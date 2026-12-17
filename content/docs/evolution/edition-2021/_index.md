---
title: "IV.3 L'édition 2021"
bookCollapseSection: true
weight: 3
---

# Chapitre IV.3 — L'édition 2021

L'édition 2021 est arrivée avec Rust 1.56, le 21 octobre 2021. Elle est
volontairement petite : la leçon de 2018 était qu'une édition doit
seulement rendre possibles les changements qui cassent du code, sans servir
de vitrine. Ce que la période a apporté de plus important (les génériques
constants, `let else`, les types associés génériques) est arrivé dans des
versions ordinaires, pour **toutes** les éditions.

Ce chapitre suit donc deux fils : ce qu'a changé l'édition 2021, avec le
compilateur d'aujourd'hui, et les fonctionnalités de la période, avec les
compilateurs qui les ont vu naître.

## Le fil rouge : la crate de 2018 passe en 2021

La crate de la boutique, migrée en 2018 au chapitre précédent, passe en 2021.
Puis l'équipe adopte les nouveautés : des palettes dont la taille est dans le
type, des extractions plus lisibles, des types associés qui empruntent.

| Ce qu'on mesure | Résultat |
|---|---|
| `[3490, 200, 4900].into_iter().collect()` | `Vec<&i32>` en 2018, `Vec<i32>` en 2021 |
| une closure qui modifie `c.lignes` pendant qu'on lit `c.client` | refusé en 2018, accepté en 2021 |
| `{:?}` sur un tableau de 33 éléments | refusé par Rust 1.46, accepté par 1.47 |
| `struct Palette<const N: usize>`, `let else`, GAT | acceptés par 1.51, 1.65, 1.65 |

## Plan du chapitre

1. [L'édition 2021](edition/) : les tableaux itérés par valeur, les
   closures qui capturent des champs, `dyn` et `..=` obligatoires,
   `cargo fix --edition`.
2. [Les génériques constants](constantes/) : la fin de la limite des 32
   éléments, des tailles dans les types.
3. [`let else` et les types associés génériques](gat/) : deux
   fonctionnalités attendues des années, stabilisées dans Rust 1.65.
