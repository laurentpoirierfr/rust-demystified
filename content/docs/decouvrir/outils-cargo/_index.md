---
title: "I.6 Cargo et ses outils"
bookCollapseSection: true
weight: 6
---

# Chapitre I.6 — Cargo et ses outils

Cargo n'est pas seulement le gestionnaire de dépendances de Rust. Il
construit, lance, teste, documente, formate et relit le code, avec une seule
commande et les mêmes conventions dans tous les projets. Un développeur qui
arrive dans un projet Rust inconnu sait déjà le construire (`cargo build`), le
tester (`cargo test`) et en lire la documentation (`cargo doc --open`). Ce
chapitre fait le tour de ces outils, et mesure ce que coûtent et rapportent
les profils de compilation.

## Le fil rouge : les outils de la boutique grandissent

Le calcul du panier du [chapitre I.5](../premier-programme/) intéresse
maintenant la comptabilité. Elle veut le chiffre d'affaires du jour par
catégorie, sur deux millions de commandes. Le code se découpe en un
**espace de travail** de deux paquets :

- **`noyau`**, une bibliothèque : le catalogue, les commandes, le calcul en
  montants décimaux exacts ;
- **`rapport`**, un programme : il simule les commandes avec une graine fixe
  et affiche le chiffre d'affaires, en texte ou, en option, en JSON.

Les sources sont dans [`exemples/outils-cargo`](https://github.com/laurentpoirierfr/rust-demystified/tree/main/exemples/outils-cargo).

## Les résultats clés

| Profil | Compilation depuis zéro | Taille de `rapport` | Calcul de 2 000 000 commandes |
|---|---|---|---|
| `dev` | 2,0 s | 6 085 Kio | 1,29 s |
| `release` | 2,7 s | 501 Kio | 0,22 s |
| `distribution` (LTO, sans symboles) | 4,9 s | 330 Kio | 0,20 s |

Le profil `dev` compile vite et donne un programme **six fois plus lent**.
Après une modification, Cargo ne recompile que ce qui a changé : 0,07 s.

## Plan du chapitre

1. [Construire](construire/) : `check`, `build`, `run`, les profils `dev` et
   `release`, un profil sur mesure, la recompilation incrémentale.
2. [La qualité du code](qualite/) : `cargo fmt`, `cargo clippy`, `cargo doc`,
   sur un brouillon qui compile mais que les outils relisent.
3. [Fonctionnalités et espaces de travail](espaces/) : une fonctionnalité
   optionnelle `json`, `cargo tree`, un `Cargo.lock` et un `target/` pour
   plusieurs paquets.
