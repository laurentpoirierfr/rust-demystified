---
title: "I.3 Go et Rust"
bookCollapseSection: true
weight: 3
---

# Chapitre I.3 — Go et Rust

Go et Rust sont nés à la même époque et visent souvent les mêmes programmes :
services réseau, outils en ligne de commande, infrastructure. Ils répondent
pourtant à l'inverse à la même question : qui rend la mémoire ? En Go, un
ramasse-miettes, pendant l'exécution. En Rust, le compilateur, qui insère la
libération à la fin de la portée du propriétaire. Ce chapitre montre ce que
ce choix change dans le code. Il le mesure ensuite sur deux programmes
identiques écrits dans les deux langages, et donne une grille pour choisir.

## Le fil rouge : le cache de paniers

Le service des paniers de la boutique garde en mémoire le million de paniers
les plus récents. Chaque requête lit un panier, ou le crée en évinçant le
plus ancien. Le soir, un traitement charge les cinq millions de lignes de
commande du jour pour calculer le chiffre d'affaires de chaque produit.

| Situation | Ce qui peut coûter |
|---|---|
| Un million de paniers qui se renouvellent sans cesse | le ramasse-miettes doit parcourir tout le cache |
| Cinq millions de lignes chargées en mémoire | la place prise par chaque chaîne de caractères |
| Une équipe qui découvre le langage | le temps d'apprentissage, et de compilation |

Résultats clés de la démonstration (Go 1.27.4, Rust 1.100.1, médiane de trois
essais) :

| Programme | Mesure | Go | Rust |
|---|---|---|---|
| agrégation | durée | 1,13 s | 1,18 s |
| agrégation | mémoire maximale | 239 Mio | 348 Mio |
| cache | durée | 4,90 s | 3,69 s |
| cache | mémoire maximale | 380 Mio | 160 Mio |
| cache | latence médiane d'une opération | 299 ns | 236 ns |
| cache | latence au 99,99ᵉ percentile | 31,3 µs | 30,1 µs |

Aucun langage ne gagne partout. Rust prend plus de mémoire pour l'agrégation,
mais 2,4 fois moins pour le cache.

## Plan du chapitre

1. [Deux façons de rendre la mémoire](memoire/) : le même panier évincé en Go
   et en Rust, le ramasse-miettes et sa marge, la libération immédiate.
2. [La même mesure](mesure/) : deux programmes identiques, compilés, mesurés
   trois fois, et expliqués.
3. [Comment choisir](choisir/) : sûreté, performance, compilation,
   déploiement, apprentissage, écosystème.
