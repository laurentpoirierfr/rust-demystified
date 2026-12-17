---
title: "IV.2 L'édition 2018"
bookCollapseSection: true
weight: 2
---

# Chapitre IV.2 — L'édition 2018

L'édition 2018 est arrivée avec Rust 1.31, le 6 décembre 2018. C'est la
première : jusque-là, tout le code était, sans le savoir, en édition 2015.
Elle a rassemblé trois ans de travaux qui rendaient Rust plus simple à
apprendre : des chemins de modules qui se comprennent, un vérificateur
d'emprunts qui accepte le code évident, des mots réservés pour `async` et
`await`.

Une édition ne change **pas** le langage de tout le monde : chaque crate
choisit la sienne dans `Cargo.toml`, et les crates de toutes les éditions se
compilent ensemble (IV.1.3). La plupart des nouveautés de 2018 sont
d'ailleurs arrivées aussi en édition 2015, quelques versions plus tard ;
seules celles qui cassaient du code existant y sont restées réservées.

## Le fil rouge : la crate de 2015 passe en 2018

La boutique migre sa crate principale. Que change le compilateur, et que
faut-il réécrire à la main ?

| Ce qu'on mesure | Résultat |
|---|---|
| `cargo fix --edition` sur la crate de 2015 | 4 lignes réécrites, aucune à la main |
| un emprunt qui finit avant la fin du bloc, Rust 1.31 en édition 2015 | 4 erreurs |
| le même en édition 2018 | accepté |
| `async fn` avec Rust 1.38, puis 1.39 | instable, puis accepté |

## Plan du chapitre

1. [Les chemins et la migration](modules/) : `crate::`, la fin
   d'`extern crate`, `cargo fix --edition`.
2. [Les durées de vie non lexicales](nll/) : quatre erreurs de Rust 1.31 en
   édition 2015, acceptées en 2018.
3. [`async` et `await`](async/) : deux mots réservés en 2018, stabilisés en
   Rust 1.39.
