---
title: "I.4 Installation"
bookCollapseSection: true
weight: 4
---

# Chapitre I.4 — Installation

Rust s'installe par **rustup**, un gestionnaire de chaînes d'outils. On
n'installe pas « Rust » une fois pour toutes. On installe des chaînes
d'outils (compilateur, Cargo, bibliothèque standard), plusieurs si besoin,
et chaque projet choisit la sienne. Ce chapitre installe Rust dans une
machine vierge, fixe la version d'un projet, puis produit un binaire statique
pour une autre cible. Il finit par l'éditeur.

## Le fil rouge : le poste du nouvel arrivant

Une développeuse rejoint l'équipe de la boutique. Elle doit pouvoir compiler
le service des paniers dès son premier jour, avec exactement la version de
Rust que l'intégration continue utilise. Ce service doit aussi tourner dans
une image de conteneur minimale.

| Situation | Ce qui peut mal tourner |
|---|---|
| Rust installé par le gestionnaire de paquets du système | une version de plusieurs mois de retard, une seule version possible |
| Chacun sur sa version de Rust | « ça compile chez moi » : un avertissement ou une erreur selon la machine |
| Le binaire copié dans une image sans bibliothèque C | il ne démarre pas : il cherche la `libc` |

Résultats clés de la démonstration (conteneur Debian 13, rustup 1.29.3) :

| Étape | Résultat |
|---|---|
| installation minimale de Rust 1.100.1 | 12 s, réseau compris ; 600 Mio dans `~/.rustup` |
| projet qui fixe sa chaîne à 1.85.0 | installée automatiquement par `cargo run`, sans rien demander |
| `rust-version = "1.100"` avec Rust 1.85.0 | refusé par Cargo, avec un message clair |
| cible `x86_64-unknown-linux-musl` | binaire statique de 532 Kio, sans aucune dépendance |

## Plan du chapitre

1. [rustup et les chaînes d'outils](rustup/) : installer, les profils, les
   composants, les canaux, mettre à jour.
2. [Fixer la version d'un projet](version/) : `rust-toolchain.toml` pour
   l'équipe, `rust-version` pour les utilisateurs d'une bibliothèque.
3. [Cibles et éditeur](cibles/) : compiler pour une autre cible, un binaire
   statique avec musl, et rust-analyzer dans l'éditeur.
