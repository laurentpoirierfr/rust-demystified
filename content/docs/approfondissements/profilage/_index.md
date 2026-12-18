---
title: "V.8 Profilage"
bookCollapseSection: true
weight: 8
---

# Chapitre V.8 — Profilage et performance

Rust est rapide, mais un programme Rust ne l'est pas d'office : il peut
allouer à chaque tour de boucle, convertir des millions de caractères pour
rien, ou trier un tableau entier pour en garder dix. Le compilateur ne
corrige pas un mauvais algorithme. La règle ne change pas d'un langage à
l'autre : **mesurer avant d'optimiser**, avec les bons outils, puis mesurer
encore pour vérifier.

## Le fil rouge : la recherche dans le catalogue

La recherche de la boutique parcourt 50 000 produits et rend les dix où le
mot cherché revient le plus souvent. Écrite vite, elle met près de 60 ms
par requête : trop pour une recherche qui se lance à chaque frappe. Le
chapitre suit la démarche complète, du profil au correctif.

| Ce qu'on mesure | Version naïve | Version corrigée |
|---|---|---|
| temps par recherche (criterion) | 58,9 ms | 5,8 ms |
| part de `to_lowercase` dans le profil | 80 % | 0 % |
| allocations par recherche | 200 078 | 16 |
| octets alloués par recherche | 22,3 Mo | 2,1 Mo |
| en profil `dev`, par rapport à `release` | 2 fois plus lent | 10 fois plus lent |

## Plan du chapitre

1. [Où passe le temps](mesurer/) : profiler par échantillonnage, lire un
   graphe de flammes, et se méfier des fonctions intégrées.
2. [Les allocations](allocations/) : les compter avec dhat, et les retirer
   de la boucle.
3. [Profils de compilation et banc d'essai](compilation/) : `dev`,
   `release`, LTO, et la vérification avec criterion.
