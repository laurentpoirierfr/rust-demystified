---
title: "VI.18 Le texte"
bookCollapseSection: true
weight: 18
---

# Chapitre VI.18 — Le texte

*Exercices du chapitre [III.1 Le texte](../../../bibliotheque/texte/).*

Trois exercices sur les libellés du catalogue : les comparer malgré leurs deux formes Unicode, les aligner en colonnes malgré les caractères larges, et en faire des adresses web.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.18.1 Deux « Café » différents](comparer/) | NFC, `to_lowercase`, clé de comparaison |
| [VI.18.2 Le bon de préparation en colonnes](colonnes/) | `unicode-width`, graphèmes, troncature |
| [VI.18.3 L'adresse web d'un produit](slug/) | NFD, marques combinantes, `with_capacity` |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi18_texte.rs), et passent `cargo test`.
