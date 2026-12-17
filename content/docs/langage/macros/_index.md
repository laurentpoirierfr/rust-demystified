---
title: "II.16 Les macros"
bookCollapseSection: true
weight: 16
---

# Chapitre II.16 — Les macros

`println!`, `vec!`, `#[derive(Debug)]`, `#[tokio::main]` : depuis le début du
livre, on utilise des **macros**. Une macro est du code qui écrit du code,
pendant la compilation. Rust en a deux sortes :

- les **macros déclaratives** (`macro_rules!`) filtrent les arguments par
  motifs, comme un `match`, et les remplacent par un gabarit ;
- les **macros procédurales** sont des fonctions Rust, compilées à part,
  qui reçoivent du code sous forme de jetons et en rendent d'autres :
  `#[derive(…)]`, attributs, macros de type fonction.

Contrairement au préprocesseur de C, elles travaillent sur l'arbre
syntaxique et non sur le texte, et elles sont **hygiéniques** : leurs
variables ne se mélangent pas à celles de l'appelant. Go n'a pas de macros,
et recourt à `go generate` pour produire du code avant la compilation.

## Le fil rouge : un catalogue de test

Les tests de la boutique répètent des produits et des cas de remise. Trois
macros les rendent lisibles, et une macro procédurale produit une fiche
client qui masque le numéro de carte.

| Ce qu'on mesure | Résultat |
|---|---|
| tests générés par `cas_de_remise!` | 10 fonctions pour 10 lignes |
| `vitrine.rs` avant et après expansion | 39 lignes, puis 93 |
| compiler la macro procédurale et `syn` | 1,8 s |

## Plan du chapitre

1. [Les macros déclaratives](declaratives/) : `catalogue!`, les
   répétitions, une macro qui génère des tests, la récursion, l'hygiène.
2. [Une macro procédurale](procedurales/) : `#[derive(Fiche)]` avec `syn`
   et `quote`, une erreur de compilation sur mesure, ce qu'elle coûte.
3. [Voir l'expansion](expansion/) : ce que le compilateur compile
   vraiment, `cargo expand`.
