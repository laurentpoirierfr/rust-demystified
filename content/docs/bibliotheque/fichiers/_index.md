---
title: "III.2 Fichiers et flux"
bookCollapseSection: true
weight: 2
---

# Chapitre III.2 — Fichiers et flux

La bibliothèque standard couvre les fichiers dans `std::fs` (ouvrir, créer,
lire d'un coup, parcourir un dossier), les flux dans `std::io` (les traits
`Read`, `Write` et `BufRead`, les tampons `BufReader` et `BufWriter`), et
les chemins dans `std::path`. Deux choix de conception la distinguent :

- **aucun tampon implicite** : un `File` écrit directement, chaque appel
  devient un appel système. Le tampon se demande, avec `BufWriter` ;
- **toutes les erreurs sont des valeurs** : `io::Result`, qu'il faut
  traiter, et qu'il vaut mieux enrichir du nom du fichier et du numéro de
  ligne.

## Le fil rouge : importer le catalogue d'un fournisseur

Chaque nuit, les fournisseurs déposent leur catalogue en CSV : un million
de lignes `référence;libellé;prix`. L'import doit tenir en mémoire, aller
vite, et dire précisément où un fichier mal formé casse.

| Un million de lignes, 35 Mo | Temps | Appels système |
|---|---|---|
| écrire directement dans le `File` | 2,4 s | 8 111 110 `write` |
| écrire à travers un `BufWriter` | 81 à 83 ms | 4 249 `write` |
| lire d'un coup (`read_to_string`) | 101 à 107 ms, 36 Mo de mémoire | 15 `read` |
| lire ligne à ligne (`read_line`) | 105 à 110 ms, 2,4 Mo de mémoire | 4 262 `read` |

## Plan du chapitre

1. [Lire un million de lignes](lire/) : d'un coup ou ligne à ligne,
   `BufReader`, `lines()` ou `read_line`, la mémoire et les appels système.
2. [Écrire](ecrire/) : `File` sans tampon, `BufWriter`, `flush` et les
   erreurs perdues.
3. [Chemins et erreurs](chemins/) : `Path` et `PathBuf`, des erreurs qui
   disent le fichier et la ligne, un fichier en Latin-1.
