---
title: "IV.4 L'édition 2024"
bookCollapseSection: true
weight: 4
---

# Chapitre IV.4 — L'édition 2024

L'édition 2024 est arrivée avec Rust 1.85, le 20 février 2025. C'est la plus
riche depuis 2018, et elle a un thème : rendre **visible** ce qui était
implicite. L'`unsafe` qui se cachait dans une déclaration ou un attribut
doit s'écrire ; les durées de vie qu'un `impl Trait` emprunte suivent une
règle simple ; les valeurs temporaires vivent moins longtemps, et cessent de
tenir des verrous à l'insu du programmeur.

## Le fil rouge : la crate de 2021 passe en 2024

La boutique appelle une fonction C, exporte un symbole pour un module de
paiement, lit sa configuration dans l'environnement et protège son stock par
un `Mutex`. La migration en 2024 révèle trois `unsafe` cachés et un verrou
tenu trop longtemps.

| Ce qu'on mesure | Résultat |
|---|---|
| `extern "C"`, `#[no_mangle]`, `set_var` en 2024 | 3 erreurs ; `cargo fix` écrit les 3 `unsafe` |
| un `if let` sur `*stock.lock()`, puis `try_lock()` dans le `else` | verrou tenu en 2021, libéré en 2024 |
| `-> impl Iterator` qui emprunte un argument | E0700 en 2021, accepté en 2024 |
| closures `async`, `let` chaînés | Rust 1.85 ; Rust 1.88 en édition 2024 seulement |

## Plan du chapitre

1. [`unsafe` là où il faut, et la portée des temporaires](edition/) :
   `unsafe extern`, `#[unsafe(no_mangle)]`, `set_var`, `cargo fix`, le verrou
   d'un `if let`.
2. [La capture des durées de vie](capture/) : `impl Trait` capture tout, et
   `use<…>` pour restreindre.
3. [Closures `async` et `let` chaînés](async/) : Rust 1.85 et 1.88, et une
   fonctionnalité réservée à l'édition 2024.
