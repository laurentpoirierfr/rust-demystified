---
title: "B.3 L'outillage et l'écosystème"
weight: 3
---

# B.3 L'outillage et l'écosystème

## Cargo et les projets

| Dans ce livre | En anglais | Ce que c'est | Chapitre |
|---|---|---|---|
| *crate* (gardé) | *crate* | l'unité de compilation : une bibliothèque ou un programme | [II.15](../../../langage/modules/crates/) |
| paquet | *package* | un `Cargo.toml` et ses sources : une bibliothèque et des programmes au plus | [II.15](../../../langage/modules/crates/) |
| module | *module* | une division d'une crate, qui délimite la visibilité | [II.15](../../../langage/modules/visibilite/) |
| réexportation | *re-export* (`pub use`) | la publication d'un nom à un autre chemin, pour une façade | [II.15](../../../langage/modules/crates/) |
| espace de travail | *workspace* | plusieurs paquets avec un seul `Cargo.lock` et un seul dossier `target/` | [I.6](../../../decouvrir/outils-cargo/espaces/) |
| fonctionnalité | *feature* | une partie optionnelle d'une crate, activée à la compilation | [I.6](../../../decouvrir/outils-cargo/espaces/) |
| profil | *profile* | un jeu d'options de compilation : `dev`, `release`, ou sur mesure | [I.6](../../../decouvrir/outils-cargo/construire/) |
| fichier de verrouillage | *lockfile* (`Cargo.lock`) | les versions exactes des dépendances, pour des constructions reproductibles | [I.6](../../../decouvrir/outils-cargo/espaces/) |
| registre | *registry* | le dépôt des crates publiées, crates.io par défaut | [II.15](../../../langage/modules/publier/) |
| retrait | *yank* | le marquage d'une version publiée pour que les nouveaux projets ne la choisissent plus | [II.15](../../../langage/modules/publier/) |
| versionnage sémantique | *semantic versioning*, *SemVer* | la convention majeure.mineure.corrective, que Cargo utilise pour choisir les versions compatibles | [II.15](../../../langage/modules/publier/) |
| analyseur de code | *linter* (Clippy) | l'outil qui signale du code correct mais douteux ; une règle est un *lint* | [I.6](../../../decouvrir/outils-cargo/qualite/) |

## Les versions de Rust

| Dans ce livre | En anglais | Ce que c'est | Chapitre |
|---|---|---|---|
| chaîne d'outils | *toolchain* | un compilateur, Cargo et la bibliothèque standard d'une version donnée | [I.4](../../../decouvrir/installation/rustup/) |
| cible | *target*, *target triple* | la plateforme pour laquelle on compile, comme `x86_64-unknown-linux-musl` | [I.4](../../../decouvrir/installation/cibles/) |
| canal de publication | *release channel* | `stable`, `beta` ou `nightly`, une nouvelle version stable toutes les six semaines | [I.1](../../../decouvrir/introduction/versions/) |
| édition | *edition* | un jeu de règles du langage, choisi par crate, qui permet d'évoluer sans casser l'existant | [IV.2](../../../evolution/edition-2018/) |
| version minimale de Rust | *MSRV*, *minimum supported Rust version* | la plus ancienne version de Rust qui compile une crate, déclarée par `rust-version` | [I.4](../../../decouvrir/installation/version/) |
| fonctionnalité instable | *unstable feature* | une fonctionnalité disponible seulement sur `nightly`, derrière `#![feature(…)]` | [IV.1](../../../evolution/stabilite/train/) |

## Les tests

| Dans ce livre | En anglais | Ce que c'est | Chapitre |
|---|---|---|---|
| test de documentation | *doctest* | un exemple de la documentation, compilé et exécuté par `cargo test` | [III.8](../../../bibliotheque/tests/unitaires/) |
| test d'intégration | *integration test* | un test dans `tests/`, qui n'utilise que l'API publique de la crate | [III.8](../../../bibliotheque/tests/integration/) |
| test de propriétés | *property-based testing* | des tests qui vérifient une règle sur de nombreuses entrées tirées au hasard | [III.8](../../../bibliotheque/tests/proprietes/) |
| réduction | *shrinking* | la recherche, après un échec, de la plus petite entrée qui échoue encore | [III.8](../../../bibliotheque/tests/proprietes/) |
| doublure | *test double*, *mock* | une implémentation de test qui remplace une dépendance | [VI.25](../../../exercices/bibliotheque/tests/doublure/) |
| banc d'essai | *benchmark* | une mesure répétée et statistique des performances, comme avec criterion | [III.8](../../../bibliotheque/tests/integration/) |

## Les bibliothèques

| Dans ce livre | En anglais | Ce que c'est | Chapitre |
|---|---|---|---|
| graphème | *grapheme cluster* | un caractère tel que l'utilisateur le perçoit, parfois fait de plusieurs points de code | [III.1](../../../bibliotheque/texte/caracteres/) |
| normalisation | *normalization* (NFC, NFD) | la mise sous une forme unique des textes qui s'écrivent de plusieurs façons | [III.1](../../../bibliotheque/texte/caracteres/) |
| sérialisation | *serialization* | la conversion d'une valeur en un format (JSON, binaire), et retour | [III.4](../../../bibliotheque/serialisation/) |
| extracteur | *extractor* | dans axum, un paramètre de gestionnaire rempli à partir de la requête | [III.6](../../../bibliotheque/http/catalogue/) |
| intergiciel | *middleware* | une couche autour des gestionnaires, pour les traces, les délais ou l'authentification | [V.7](../../../approfondissements/observabilite/traces/) |
| réserve de connexions | *connection pool* | des connexions ouvertes d'avance et partagées entre les requêtes | [III.9](../../../bibliotheque/horizon/base/) |
| *span* (gardé) | *span* | dans tracing, une période nommée avec ses champs, qui donne leur contexte aux événements | [III.7](../../../bibliotheque/traces/spans/) |
| abonné | *subscriber* | dans tracing, ce qui reçoit les événements et les écrit ou les envoie | [III.7](../../../bibliotheque/traces/evenements/) |
| idempotence | *idempotency* | la propriété d'une opération qui, répétée, a le même effet qu'une fois | [III.6](../../../bibliotheque/http/paiement/) |
