---
title: "I.5 Premier programme"
bookCollapseSection: true
weight: 5
---

# Chapitre I.5 — Premier programme

Un programme Rust est un **paquet** (*package*) Cargo : un dossier, un fichier
`Cargo.toml`, des sources dans `src/`. Ce chapitre en écrit un de bout en
bout. Il crée le paquet, écrit une première version, la teste, découvre un
bug, puis ajoute une dépendance pour le corriger. Chaque étape est rejouée par
un script depuis un dossier vide, et sa sortie recopiée telle quelle.

## Le fil rouge : le total du panier

L'équipe de la boutique veut un petit outil en ligne de commande. On lui
passe les lignes d'un panier, il affiche le total :

```sh
panier "Café en grains:3:10.10" "Filtre:1:0.20"
```

| Étape | Ce qui se passe |
|---|---|
| première version, prix en `f64` | le total affiché est `30.499999999999996 €` |
| un test d'intégration | il attend `30.50` et échoue |
| une dépendance, `rust_decimal` | montants décimaux exacts : `30.50 €`, et tous les tests passent |

## Plan du chapitre

1. [Un paquet et un programme](programme/) : `cargo new`, `Cargo.toml`,
   `main.rs` et `lib.rs`, les erreurs en `Result`, et le premier bug.
2. [Tester](test/) : tests unitaires, tests d'intégration, tests de
   documentation, et un test qui échoue.
3. [Une dépendance](dependance/) : `cargo add`, les versions et `Cargo.lock`,
   `cargo tree`, et le bug corrigé.
