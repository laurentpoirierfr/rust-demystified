---
title: "I.4.2 Fixer la version d'un projet"
weight: 2
---

# I.4.2 Fixer la version d'un projet

## « Ça compile chez moi »

La nouvelle développeuse a Rust 1.100. L'intégration continue tourne encore
en 1.85. Un collègue a gardé 1.92. Le même code peut donner un avertissement
de Clippy chez l'un et pas chez l'autre, ou utiliser une fonction de la
bibliothèque standard que l'intégration continue ne connaît pas encore. Deux
fichiers règlent ce problème, à deux niveaux :

| Fichier | Qui le lit | Ce qu'il dit |
|---|---|---|
| `rust-toolchain.toml` | rustup | « ce projet se compile avec **cette** chaîne d'outils » |
| `rust-version` dans `Cargo.toml` | Cargo | « ce paquet exige **au moins** cette version de Rust » |

## `rust-toolchain.toml` : la même chaîne pour toute l'équipe

À la racine du projet de la boutique
([`rust-toolchain.toml`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/installation/boutique/rust-toolchain.toml)) :

```toml
[toolchain]
channel = "1.85.0"
profile = "minimal"
```

Dans ce dossier, chaque appel à `cargo` ou `rustc` passe par cette chaîne. Le
script de la [page précédente](../rustup/demo.sh) le montre dans le
conteneur, où seule la 1.100.1 est installée. Sortie :
[`resultats.txt`](resultats.txt).

```text
== 2. un projet qui fixe sa chaîne d'outils (rust-toolchain.toml : 1.85.0)
-- cargo run (la chaîne 1.85.0 n'est pas encore installée)
info: syncing channel updates for 1.85.0-x86_64-unknown-linux-gnu
info: latest update on 2025-02-20 for version 1.85.0 (4d91de4e4 2025-02-17)
info: downloading 3 components
warn: the missing active toolchain `1.85.0-x86_64-unknown-linux-gnu` has been auto-installed
warn: this might cause rustup commands to take longer time to finish than expected
info: you may opt out with `RUSTUP_AUTO_INSTALL=0` or `rustup set auto-install disable`
Boutique prête (x86_64, linux)
-- rustc --version, dans le projet puis ailleurs
rustc 1.85.0 (4d91de4e4 2025-02-17)
rustc 1.100.1 (20ddd0171 2026-11-25)
1.85.0-x86_64-unknown-linux-gnu (overridden by '/tmp/boutique/rust-toolchain.toml')
```

Au premier `cargo run`, rustup voit que la chaîne demandée manque. Il la
télécharge et l'installe, puis exécute le programme. Dans le projet,
`rustc --version` répond 1.85.0 ; ailleurs, 1.100.1. La dernière ligne dit
qui a décidé : le fichier `rust-toolchain.toml`.

> [!NOTE]
> rustup 1.29 signale cette installation automatique par un avertissement,
> et la déconseille désormais pour les commandes `rustup` elles-mêmes. Dans
> une intégration continue, mieux vaut l'écrire explicitement :
> `rustup toolchain install` sans argument installe la chaîne du fichier, et
> `RUSTUP_AUTO_INSTALL=0` interdit tout téléchargement imprévu.

L'ordre de priorité, du plus fort au plus faible :

1. `cargo +1.92.0 …` sur la ligne de commande ;
2. la variable d'environnement `RUSTUP_TOOLCHAIN` ;
3. une surcharge posée sur le dossier (`rustup override set 1.92.0`) ;
4. le fichier `rust-toolchain.toml`, cherché dans le dossier courant et ses
   parents ;
5. la chaîne par défaut (`rustup default`).

## `rust-version` : ce qu'une bibliothèque exige

Une bibliothèque publiée sur crates.io ne peut pas imposer sa chaîne d'outils
à ceux qui l'utilisent. Elle annonce plutôt la **version minimale** de Rust
qu'elle exige, sa MSRV (*minimum supported Rust version*), dans
`Cargo.toml` :

```toml
[package]
name = "boutique"
edition = "2024"
rust-version = "1.85"
```

Si le compilateur est plus ancien, Cargo refuse de compiler, avant même
d'essayer. Le script a monté l'exigence à 1.100 en gardant la chaîne 1.85.0 :

```text
== 3. rust-version = "1.100" avec la chaîne 1.85.0
error: rustc 1.85.0 is not supported by the following package:
  boutique@0.1.0 requires rustc 1.100

(code de sortie : 101)
```

Le message dit exactement quoi faire, là où un compilateur trop ancien
aurait produit des erreurs obscures sur une syntaxe qu'il ne connaît pas.

Depuis l'édition 2024, le résolveur de dépendances de Cargo tient aussi
compte de `rust-version`. Entre deux versions d'une dépendance, il préfère
celle qui reste compatible avec la MSRV du projet.

> [!TIP]
> Pour un service, fixer `rust-toolchain.toml` sur une version précise, et la
> monter volontairement, dans une demande de fusion à part. Pour une
> bibliothèque, déclarer `rust-version` et la vérifier dans l'intégration
> continue avec cette version.

La [page suivante](../cibles/) change de cible : le même projet, compilé en
binaire statique.
