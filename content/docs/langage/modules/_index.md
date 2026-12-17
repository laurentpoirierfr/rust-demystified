---
title: "II.15 Modules et crates"
bookCollapseSection: true
weight: 15
---

# Chapitre II.15 — Modules et crates

Rust découpe un programme à deux niveaux :

- la **crate** est l'unité de compilation et de publication : une
  bibliothèque ou un exécutable, compilé d'un bloc, publié sur crates.io ;
- le **module** découpe une crate en espaces de noms, et surtout en
  frontières de **visibilité** : tout est privé par défaut, et `pub` ouvre,
  module par module.

Un **paquet** (*package*) Cargo contient une bibliothèque, des exécutables,
ou les deux ; un **espace de travail** (*workspace*) réunit plusieurs
paquets, comme celui des exemples de ce livre.

C'est plus proche de Java (paquetages, `private`, `public`) que de Go, où
la visibilité tient à la casse de l'initiale et le module au dossier. La
différence avec les deux : la visibilité est **par défaut fermée**, et un
niveau intermédiaire, `pub(crate)`, ouvre à toute la crate sans ouvrir au
monde.

## Le fil rouge : le noyau de la boutique

Le catalogue, le panier et les règles de remise forment une bibliothèque,
`boutique-noyau`, utilisée par la caisse, le back-office, et peut-être un
jour par d'autres équipes. Ce qui est public devient une promesse : on ne
pourra plus le changer sans casser leurs programmes.

| Ce qu'on cache | Comment | Refus si on y touche |
|---|---|---|
| le prix d'un produit, modifiable seulement par `changer_prix` | champ privé | E0616 |
| les règles de remise, qui changent sans prévenir | module privé | E0603 |
| le prix d'achat, utile au calcul de marge | `pub(crate)` | E0616, depuis une autre crate |

## Plan du chapitre

1. [Modules et visibilité](visibilite/) : `mod`, fichiers et dossiers,
   `pub`, champs privés, `use` et `self`, `super`, `crate`.
2. [Crates, tests et fonctionnalités](crates/) : `pub(crate)`, la
   réexportation et le prélude, les tests de module et de documentation,
   les fonctionnalités optionnelles.
3. [Publier](publier/) : les métadonnées de `Cargo.toml`, `cargo package`,
   la gestion sémantique des versions, docs.rs.
