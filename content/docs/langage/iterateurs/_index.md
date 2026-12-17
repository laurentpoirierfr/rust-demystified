---
title: "II.10 Closures et itérateurs"
bookCollapseSection: true
weight: 10
---

# Chapitre II.10 — Closures et itérateurs

Une **fermeture** (*closure*) est une fonction anonyme qui capture des
variables de son environnement : `|p| p > seuil` lit `seuil`, défini plus
haut. Un **itérateur** produit des valeurs une à une, et des **adaptateurs**
(`filter`, `map`, `take`…) le transforment en un autre itérateur, jusqu'à un
**consommateur** (`sum`, `collect`, `count`…) qui déclenche le calcul.

Les deux vont ensemble : presque chaque adaptateur prend une fermeture. Et
ils promettent la même chose que les génériques : une chaîne d'itérateurs
compile vers le même code machine qu'une boucle écrite à la main. Ce chapitre
le vérifie, instruction par instruction.

## Le fil rouge : le chiffre d'affaires par catégorie

Le back-office calcule le chiffre d'affaires de chaque catégorie de produits
sur un million de ventes, sans les ventes remboursées. Écrit en boucle
`while` avec un index, ou en `iter().filter().map().sum()`.

| 10 millions de ventes, 8 catégories | Boucle | Itérateurs |
|---|---|---|
| temps, trois exécutions | 119,5 à 121,8 ms | 119,4 à 120,4 ms |
| instructions de la fonction | 49 | 49 |
| instructions différentes | 3 | 3 |

## Plan du chapitre

1. [Les fermetures](fermetures/) : ce qu'elles capturent, `Fn`, `FnMut`,
   `FnOnce`, `move`, une fermeture rendue par une fonction.
2. [Des itérateurs paresseux](paresse/) : adaptateurs et consommateurs, rien
   ne se passe avant la consommation, `fold`.
3. [Boucle ou itérateurs : le coût](cout/) : le temps mesuré, et le code
   assembleur des deux versions comparé ligne à ligne.
