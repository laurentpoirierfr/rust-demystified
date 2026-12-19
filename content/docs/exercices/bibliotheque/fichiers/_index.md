---
title: "VI.19 Fichiers et flux"
bookCollapseSection: true
weight: 19
---

# Chapitre VI.19 — Fichiers et flux

*Exercices du chapitre [III.2 Fichiers et flux](../../../bibliotheque/fichiers/).*

Trois exercices sur les entrées et sorties : lire un journal ligne à ligne depuis n'importe quelle source, exporter sans perdre l'erreur du dernier vidage, et des erreurs qui disent le fichier et la ligne.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.19.1 Le journal des commandes](lire/) | `BufRead`, `read_line`, tampon réutilisé |
| [VI.19.2 L'export qui ne perd rien](ecrire/) | `BufWriter`, `into_inner`, erreur au vidage |
| [VI.19.3 Le fichier et la ligne](chemins/) | `Path`, `PathBuf`, erreur avec contexte |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi19_fichiers.rs), et passent `cargo test`.
