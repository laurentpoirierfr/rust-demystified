---
title: "I.1 Introduction"
bookCollapseSection: true
weight: 1
---

# Chapitre I.1 — Introduction

Rust promet ce qu'aucun langage répandu n'offrait avant lui : la sûreté de la
mémoire sans ramasse-miettes. Les erreurs qui corrompent la mémoire, ou qui
laissent deux fils d'exécution modifier la même donnée, sont refusées à la
compilation. Le programme qui s'exécute n'a ni ramasse-miettes ni contrôle
caché. Ce chapitre montre le problème que Rust résout, sur un bug de quatre
lignes écrit en C++, en Go et en Rust. Il montre aussi comment le langage
évolue sans casser le code existant.

## Le fil rouge : le panier qui grandit

Dans la boutique, une fonction garde une référence sur la première ligne du
panier, le moulin à café, pour en changer la quantité. Entre-temps, le client
ajoute un filtre. Le panier, plein, déménage dans un tableau plus grand.
L'écriture suivante vise l'ancien emplacement.

| Situation | Ce qui peut mal tourner |
|---|---|
| Le panier grandit pendant qu'une référence pointe sur une ligne | La modification est perdue, ou écrite dans une mémoire libérée |
| Deux clients achètent le dernier moulin en même temps | Le stock est décrémenté deux fois : un moulin vendu qui n'existe pas |
| Une bibliothèque de 2015 utilise un mot devenu réservé | Le code ancien ne compile plus |

Résultats clés de la démonstration (Rust 1.100.1, g++ 15.2, Go 1.27.4) :

| Variante | Ce qui se passe | Résultat |
|---|---|---|
| C++, compilé normalement | compile, s'exécute, affiche `Moulin à café : 1` | ❌ modification perdue, comportement indéfini |
| C++, avec AddressSanitizer | `heap-use-after-free` à la ligne 19 | ⚠️ détecté, mais seulement à l'exécution |
| Go | compile, s'exécute, affiche `Moulin à café : 1` | ❌ modification perdue sans bruit |
| Rust | refusé à la compilation : `E0499` | ✅ le bug n'existe pas |
| Rust, dernier moulin | refusé (`E0499`), puis corrigé par un `Mutex` : une vente | ✅ |
| Rust, éditions 2015 et 2024 | les deux paquets compilent dans le même programme | ✅ |

## Plan du chapitre

1. [Le bug que personne ne voit](memoire/) : les failles mémoire, 70 % des
   vulnérabilités chez Microsoft et Chromium, et le même bug de panier en C++
   et en Go.
2. [Le compilateur comme relecteur](compilateur/) : la règle des emprunts, le
   message de `rustc` lu ligne par ligne, et le dernier moulin protégé.
3. [Stabilité, éditions et versions](versions/) : une version toutes les six
   semaines, des éditions qui changent le langage sans casser le code, et ce
   que Rust ne promet pas.
