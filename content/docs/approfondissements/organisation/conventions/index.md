---
title: "V.17.3 Les conventions"
weight: 3
---

# V.17.3 Les conventions

## Déclarer une fois, hériter partout

Le chapitre I.6 a présenté `[workspace.package]` et
`[workspace.dependencies]`. Dans un espace de plusieurs crates, ils
évitent dix versions de tokio et dix licences à tenir à jour
([`espace/Cargo.toml`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/organisation/espace/Cargo.toml)) :

```toml
# Ce que chaque paquet hérite avec `version.workspace = true`, etc.
[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.100"
license = "MIT"
publish = false

# Une version par dépendance, pour tout l'espace.
[workspace.dependencies]
axum = "0.8"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["macros", "rt-multi-thread", "net"] }
tower = { version = "0.5", features = ["util"] }
boutique-domaine = { path = "crates/boutique-domaine" }
```

Chaque crate ne dit que ce qui lui est propre
([`crates/boutique-domaine/Cargo.toml`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/organisation/espace/crates/boutique-domaine/Cargo.toml)) :

```toml
[package]
name = "boutique-domaine"
description = "Le catalogue et le panier, sans web, sans base, sans exécuteur."
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
publish.workspace = true

[dependencies]
serde.workspace = true

[lints]
workspace = true
```

Sortie du script [`demo.sh`](../crate/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- ce que chaque paquet hérite de l’espace
   boutique-api       0.1.0  édition 2024  rust 1.100  MIT
   boutique-domaine   0.1.0  édition 2024  rust 1.100  MIT
   xtask              0.1.0  édition 2024  rust 1.100  MIT
```

## Les mêmes lints pour tous

```toml
# Les mêmes règles pour tous les paquets, avec `[lints] workspace = true`.
[workspace.lints.rust]
unsafe_code = "forbid"
missing_docs = "warn"

[workspace.lints.clippy]
unwrap_used = "warn"
```

Les règles de l'équipe sont dans le dépôt, et non dans un `#![deny]`
recopié en tête de chaque crate, ou dans la mémoire de chacun :

```text
-- [workspace.lints] : du code unsafe dans le domaine
   error: usage of an `unsafe` block
   = note: requested on the command line with `-F unsafe-code`
   error: could not compile `boutique-domaine` (lib) due to 1 previous error
```

Cargo transmet ces lints à rustc comme des options (`-F` pour
`forbid`), d'où la note. Une crate qui a vraiment besoin de `unsafe`
(une liaison avec du C, chapitre II.17) ne l'hérite pas : l'exception se
voit dans son `Cargo.toml`, et se discute en revue.

## `xtask` : les tâches du projet, en Rust

Les projets accumulent des tâches : générer du code, préparer une
version, vérifier une règle. Plutôt qu'un `Makefile` ou des scripts
shell qui ne tournent pas sous Windows, la convention **xtask** en fait un
paquet Rust de l'espace, lancé par un alias
([`.cargo/config.toml`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/organisation/espace/.cargo/config.toml)) :

```toml
[alias]
xtask = "run --quiet --package xtask --"
```

Ici, `cargo xtask architecture` lit `cargo metadata` et vérifie la
règle que l'espace de travail ne fait qu'annoncer : le domaine ne dépend
ni du web, ni de l'exécuteur, ni de la base, même indirectement
([`xtask/src/main.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/organisation/espace/xtask/src/main.rs)) :

```rust
const INTERDITS_AU_DOMAINE: [&str; 4] = ["axum", "tokio", "hyper", "sqlx"];
```

```text
-- cargo xtask architecture
   boutique-domaine dépend de 7 paquets : ["proc-macro2", "quote", "serde", "serde_core", "serde_derive", "syn", "unicode-ident"]
   architecture respectée
-- quelqu’un ajoute tokio au domaine
   règle enfreinte : boutique-domaine dépend de tokio
   code de sortie : 1
```

Lancée dans la CI (chapitre V.13), la tâche transforme une convention en
refus. La liste des dépendances contient aussi celles d'autres systèmes
(`windows-sys`, `wasi`) : `cargo metadata` résout pour toutes les
plateformes à la fois.

## Une liste à reprendre

- **Arborescence de Cargo** : `src/lib.rs`, `src/main.rs`, `src/bin/`,
  `tests/`, `examples/`, `benches/`, sans `[[bin]]` ni `path =`.
- **`main.rs` mince**, tout le code dans la bibliothèque.
- **Modules par fonctionnalité**, nommés par le métier ; pas de `utils`.
  `nom.rs` et `nom/` plutôt que `nom/mod.rs`.
- **API publique choisie** : modules privés, `pub use` à la racine.
- **Découper** pour des dépendances, une réutilisation ou une frontière,
  pas par principe ; mesurer avant de découper pour le temps.
- **Espace de travail** : racine virtuelle, `crates/<préfixe>-<nom>`, un
  `Cargo.lock` versionné.
- **Hériter** métadonnées, dépendances et lints de l'espace.
- **Fichiers de configuration à la racine** : `rust-toolchain.toml` (la
  version de Rust de l'équipe, chapitre I.4), `rustfmt.toml`,
  `clippy.toml`, `deny.toml` (chapitre V.13), `.cargo/config.toml`.
- **`xtask`** pour les tâches du projet et les règles d'architecture.

## Ce qu'il faut retenir du chapitre

- **Cargo découvre les cibles** d'après leur emplacement : suivre ses
  conventions, c'est être lisible par tous et par les outils.
- **`main.rs` assemble, `lib.rs` contient** : tout ce qui est dans la
  bibliothèque se teste et se réutilise.
- **Des modules par métier**, une API publique réexportée : l'arborescence
  reste libre de changer.
- **Découper en crates** sépare les dépendances (48 paquets contre 8, 8,2 s
  contre 3,4 s pour tester le domaine), mais ne change rien à
  l'incrémental d'un petit projet.
- **L'espace de travail centralise** versions, métadonnées et lints.
- **`xtask`** fait d'une règle d'architecture un refus dans la CI.
