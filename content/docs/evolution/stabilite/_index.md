---
title: "IV.1 De Rust 1.0 à l'édition 2018"
bookCollapseSection: true
weight: 1
---

# Chapitre IV.1 — De Rust 1.0 à l'édition 2018

Rust 1.0 est sorti le 15 mai 2015, après cinq ans de travaux pendant
lesquels le langage changeait de semaine en semaine : le ramasse-miettes,
les tâches légères et la moitié de la syntaxe avaient disparu en route. Avec
la version 1.0 vient une promesse : **la stabilité sans stagnation**. Le
code qui compile avec une version stable compilera avec les suivantes, et
le langage continuera pourtant d'évoluer, toutes les six semaines.

Cette partie raconte cette évolution avec les vrais compilateurs de chaque
époque, installés par `rustup` : `rustup toolchain install 1.0.0` télécharge
le compilateur de mai 2015, qui fonctionne encore.

## Le fil rouge : du code de 2015

La boutique a commencé avec Rust 1.0. Que devient son code onze ans et cent
versions plus tard ?

| Ce qu'on mesure | Résultat |
|---|---|
| un programme de mai 2015, compilé par Rust 1.100.1 | inchangé, même sortie |
| `let x: u8 = 256;` | avertissement en 1.0 (et `0` à l'exécution), erreur aujourd'hui |
| de Rust 1.0 à Rust 1.100 | 4 214 jours, 42,1 jours par version |
| l'opérateur `?` | refusé par Rust 1.12, accepté par Rust 1.13 |

## Plan du chapitre

1. [La promesse de stabilité](promesse/) : du code de 2015 qui compile
   toujours, et ce que la promesse permet de changer.
2. [Le train de six semaines](train/) : nightly, beta, stable, les
   fonctionnalités instables, mesurés sur les compilateurs installés.
3. [L'opérateur `?`](interrogation/) : de `try!` à `?`, le parcours d'une
   fonctionnalité, et pourquoi il a fallu une édition.
