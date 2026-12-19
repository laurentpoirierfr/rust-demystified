---
title: "A.3 Les commandes"
weight: 3
---

# A.3 Les commandes

Les commandes de la chaîne d'outils, rangées par geste, avec le chapitre qui
les montre en action. Les versions utilisées par ce livre, relevées par la
[démonstration](../syntaxe/demo.sh) (sortie : [`resultats.txt`](resultats.txt)) :

```text
   $ rustup --version
   rustup 1.29.4 (373310ae7 2026-12-15)
   $ rustc --version
   rustc 1.100.1 (20ddd0171 2026-11-25)
   $ cargo --version
   cargo 1.100.1 (3acc79c0c 2026-11-05)
   $ cargo fmt --version
   rustfmt 1.11.0-stable (20ddd01716 2026-11-25)
   $ cargo clippy --version
   clippy 0.1.100 (20ddd01716 2026-11-25)
   $ rustdoc --version
   rustdoc 1.100.1 (20ddd0171 2026-11-25)
```

## rustup : les chaînes d'outils

| Je veux | J'écris | Chapitre |
|---|---|---|
| mettre Rust à jour | `rustup update` | [I.4](../../../decouvrir/installation/rustup/) |
| fixer la version d'un projet | un fichier `rust-toolchain.toml` (`channel = "1.100.1"`) | [I.4](../../../decouvrir/installation/version/) |
| installer une autre version | `rustup toolchain install nightly` | [I.4](../../../decouvrir/installation/rustup/) |
| lancer une commande avec une autre version | `cargo +nightly miri test` | [II.17](../../../langage/ffi/miri/) |
| compiler pour une autre cible | `rustup target add x86_64-unknown-linux-musl` | [I.4](../../../decouvrir/installation/cibles/) |
| ajouter un composant | `rustup component add clippy rustfmt` | [I.4](../../../decouvrir/installation/rustup/) |
| lire la documentation hors ligne | `rustup doc --std` | |

## Le projet

| Je veux | J'écris | Chapitre |
|---|---|---|
| créer un programme, une bibliothèque | `cargo new boutique`, `cargo new --lib tarifs` | [I.5](../../../decouvrir/premier-programme/) |
| ajouter une dépendance | `cargo add serde --features derive` | [I.5](../../../decouvrir/premier-programme/dependance/) |
| voir l'arbre des dépendances | `cargo tree`, `cargo tree -i serde` | [I.6](../../../decouvrir/outils-cargo/espaces/) |
| mettre à jour le `Cargo.lock` | `cargo update`, `cargo update -p serde` | [I.6](../../../decouvrir/outils-cargo/espaces/) |
| lire la description du projet | `cargo metadata --format-version 1` | [V.17](../../../approfondissements/organisation/conventions/) |
| une tâche propre au projet | `cargo xtask …` (un alias dans `.cargo/config.toml`) | [V.17](../../../approfondissements/organisation/conventions/) |

## Construire et lancer

| Je veux | J'écris | Chapitre |
|---|---|---|
| vérifier que ça compile, vite | `cargo check` | [I.6](../../../decouvrir/outils-cargo/construire/) |
| compiler, lancer | `cargo build`, `cargo run -- arguments` | [I.6](../../../decouvrir/outils-cargo/construire/) |
| compiler optimisé | `cargo build --release`, `--profile nom` | [I.6](../../../decouvrir/outils-cargo/construire/) |
| un paquet d'un espace de travail | `cargo run -p boutique-api` | [I.6](../../../decouvrir/outils-cargo/espaces/) |
| une fonctionnalité optionnelle | `cargo build --features json` | [I.6](../../../decouvrir/outils-cargo/espaces/) |
| repartir de zéro | `cargo clean` | |
| voir le code des macros développé | `cargo expand` (`cargo install cargo-expand`) | [II.16](../../../langage/macros/expansion/) |

## La qualité

| Je veux | J'écris | Chapitre |
|---|---|---|
| formater | `cargo fmt`, `cargo fmt --check` en CI | [I.6](../../../decouvrir/outils-cargo/qualite/) |
| les remarques du linter | `cargo clippy --all-targets -- -D warnings` | [I.6](../../../decouvrir/outils-cargo/qualite/) |
| la documentation | `cargo doc --open` | [I.6](../../../decouvrir/outils-cargo/qualite/) |
| tester, un test, avec la sortie | `cargo test`, `cargo test nom`, `cargo test -- --nocapture` | [III.8](../../../bibliotheque/tests/) |
| tester plus vite en CI | `cargo nextest run` | [V.13](../../../approfondissements/cicd/pipeline/) |
| mesurer | `cargo bench` (avec criterion) | [III.8](../../../bibliotheque/tests/integration/) |
| profiler | `cargo flamegraph` | [V.8](../../../approfondissements/profilage/mesurer/) |
| traquer le comportement indéfini | `cargo +nightly miri test` | [II.17](../../../langage/ffi/miri/) |
| passer à une nouvelle édition | `cargo fix --edition` | [IV.4](../../../evolution/edition-2024/edition/) |

## Sécurité et publication

| Je veux | J'écris | Chapitre |
|---|---|---|
| les vulnérabilités connues des dépendances | `cargo audit` | [V.6](../../../approfondissements/securite/tls-audit/) |
| licences, doublons, sources autorisées | `cargo deny check` | [V.13](../../../approfondissements/cicd/dependances/) |
| préparer, publier une crate | `cargo package`, `cargo publish` | [II.15](../../../langage/modules/publier/) |
| retirer une version publiée | `cargo yank --version 0.2.0` | [II.15](../../../langage/modules/publier/) |
