---
title: "II.11 Collections et chaînes"
bookCollapseSection: true
weight: 11
---

# Chapitre II.11 — Collections et chaînes

La bibliothèque standard fournit les collections usuelles : `Vec<T>`, le
tableau qui grandit, `HashMap<K, V>` et `BTreeMap<K, V>`, les tables
associatives, `HashSet` et `BTreeSet`, `VecDeque`, `BinaryHeap`. Rien de
neuf pour qui vient de Java ou de Go, sauf deux choses : la possession
s'applique aux clés et aux valeurs, et chaque choix (hachage ou arbre,
fonction de hachage) est visible et mesurable.

Les chaînes, elles, surprennent. Rust en a deux types : `String`, qui
possède son texte, et `&str`, qui en emprunte une tranche. Toutes deux sont
garanties en **UTF-8**, et cette garantie interdit ce que tous les autres
langages permettent : `nom[0]`.

## Le fil rouge : le catalogue

Le catalogue se cherche par référence (`REF-000042`), se regroupe par
catégorie, se trie par prix, par catégorie puis prix, par nom. Les noms ont
des accents : « Théière », « Éthiopie ».

| Chercher une référence, 1 000 000 de produits | Temps |
|---|---|
| `Vec`, parcours | 2,8 à 2,9 ms |
| `Vec` trié, dichotomie | 532 à 537 ns |
| `BTreeMap` | 293 à 300 ns |
| `HashMap`, SipHash par défaut | 67 à 68 ns |
| `HashMap`, FNV | 38 ns |

## Plan du chapitre

1. [Le catalogue dans une `HashMap`](catalogue/) : insertion, recherche,
   l'API `entry`, l'ordre d'itération, cinq façons de chercher mesurées.
2. [Les ordres de tri](tris/) : `sort_by_key`, `then_with`, `Reverse`, la
   stabilité, les accents.
3. [`String`, `&str` et UTF-8](chaines/) : octets et caractères, tranches,
   l'indexation refusée, `&str` en paramètre.
