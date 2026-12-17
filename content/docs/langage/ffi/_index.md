---
title: "II.17 FFI, unsafe et Miri"
bookCollapseSection: true
weight: 17
---

# Chapitre II.17 — FFI, `unsafe` et Miri

Tout ce que le compilateur a refusé jusqu'ici, il l'a refusé parce qu'il ne
pouvait pas **prouver** que le programme était sûr. Certaines choses ne se
prouvent pas : appeler une bibliothèque écrite en C, dont il ne voit pas le
code ; manipuler de la mémoire brute pour écrire une structure de données
que les règles d'emprunt ne savent pas décrire. Pour celles-là, Rust a le
mot-clé **`unsafe`** : un bloc où le programmeur prend la responsabilité de
ce que le compilateur ne peut pas vérifier.

`unsafe` ne désactive pas le contrôle d'emprunt. Il autorise cinq choses de
plus, dont les deux principales : déréférencer un pointeur brut, et appeler
une fonction marquée `unsafe` (dont toutes les fonctions C). Une erreur dans
un bloc `unsafe` produit un **comportement indéfini** : le programme peut
faire n'importe quoi, y compris sembler marcher. **Miri**, un interpréteur
du langage intermédiaire de Rust, détecte une grande partie de ces erreurs.

## Le fil rouge : la bibliothèque de taxes en C

La comptabilité utilise depuis vingt ans une bibliothèque C qui connaît les
taux de TVA et produit les mentions légales. On ne la réécrit pas : la
caisse l'appelle, derrière une API Rust sûre.

| Ce qu'on mesure | Résultat |
|---|---|
| TVA de 10 millions de montants, un appel C | 8,2 ms (Rust : 7,1 ms) |
| la même, un appel C par montant | 22,7 ms |
| `get_unchecked` contre `montants[i]` | 17,0 ms contre 17,7 à 17,9 ms |
| quatre défauts `unsafe` : détectés en release, en debug, par Miri | 0, 1, 4 |

## Plan du chapitre

1. [Appeler la bibliothèque C](appeler-c/) : `build.rs`, `unsafe extern`,
   `CString` et `CStr`, une API sûre autour d'appels non sûrs, le coût d'un
   appel.
2. [Écrire du code `unsafe`](unsafe/) : ce qu'autorise `unsafe`, une
   abstraction sûre, les commentaires `SAFETY`, `get_unchecked` mesuré.
3. [Miri](miri/) : quatre défauts qui semblent marcher, et que Miri trouve.
