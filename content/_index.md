---
title: Rust Demystified
bookToC: false
---

# Rust Demystified

*Le langage Rust, ses outils et son évolution. Édition Rust 1.100, édition 2024.*

## Préface

Ce livre présente Rust dans son ensemble : le langage, ses outils, sa
bibliothèque standard et son écosystème, et la façon dont il a évolué depuis
la version 1.0. Il s'adresse à des développeurs qui connaissent déjà un autre
langage, Go, Java, Python ou JavaScript, et veulent comprendre ce que Rust fait
autrement, et pourquoi.

Un même fil rouge traverse les chapitres : **la boutique en ligne** (clients,
paniers, commandes, stock, paiements), dont le code Rust grandit d'un chapitre
à l'autre. Chaque notion y est montrée sur un cas concret, puis démontrée par un
programme qui compile, s'exécute et dont la sortie est recopiée telle quelle.
Le compilateur a souvent le dernier mot : quand il refuse un programme, le livre
montre son message, et explique ce qu'il protège.

## Table des matières

Six parties et deux annexes ; chaque titre mène au chapitre. La partie IV
suit les nouvelles versions de Rust, et s'allongera avec elles.

### Partie I — Découvrir Rust

- **I.1** [Introduction](docs/decouvrir/introduction/) : pourquoi Rust, la sûreté mémoire sans ramasse-miettes, la stabilité, les éditions et le rythme des versions.
- **I.2** [Les grands projets écrits en Rust](docs/decouvrir/projets-rust/) : du noyau Linux aux navigateurs, des outils en ligne de commande à l'infrastructure.
- **I.3** [Go et Rust](docs/decouvrir/go-et-rust/) : ramasse-miettes ou possession, la même mesure dans les deux langages, et comment choisir.
- **I.4** [Installation](docs/decouvrir/installation/) : rustup, les chaînes d'outils, rust-analyzer et l'éditeur.
- **I.5** [Premier programme](docs/decouvrir/premier-programme/) : un paquet, un programme, un test et une dépendance, de bout en bout.
- **I.6** [Cargo et ses outils](docs/decouvrir/outils-cargo/) : construire, tester, documenter, clippy, rustfmt, les espaces de travail.

### Partie II — Le langage

- **II.1** [Variables, mutabilité et types](docs/langage/variables/) : liaisons immuables par défaut, types scalaires et composés, inférence, masquage.
- **II.2** [Expressions et contrôle de flux](docs/langage/expressions/) : tout est expression, `if`, `loop`, `while`, `for`, et les blocs qui rendent une valeur.
- **II.3** [La possession](docs/langage/possession/) : un seul propriétaire, le déplacement, la copie, et `Drop`.
- **II.4** [Les emprunts](docs/langage/emprunts/) : références partagées ou exclusives, et la règle qui empêche les accès concurrents.
- **II.5** [Les durées de vie](docs/langage/durees-de-vie/) : ce que le compilateur vérifie, les annotations, et quand les écrire.
- **II.6** [Structures, énumérations et filtrage par motif](docs/langage/enumerations/) : types algébriques, `match`, `if let`, `let else`.
- **II.7** [Gestion des erreurs](docs/langage/erreurs/) : `Option`, `Result`, l'opérateur `?`, `panic!`, thiserror et anyhow.
- **II.8** [Les traits](docs/langage/traits/) : comportements partagés, implémentations par défaut, traits standard et objets traits.
- **II.9** [Les génériques](docs/langage/generiques/) : fonctions et types génériques, contraintes, monomorphisation, types associés.
- **II.10** [Closures et itérateurs](docs/langage/iterateurs/) : capture, `Fn`, `FnMut`, `FnOnce`, adaptateurs paresseux, coût nul.
- **II.11** [Les collections](docs/langage/collections/) : `Vec`, `String` et `&str`, `HashMap`, `BTreeMap`, et leurs pièges.
- **II.12** [Les pointeurs intelligents](docs/langage/pointeurs/) : `Box`, `Rc`, `RefCell`, `Arc`, `Weak`, et la mutabilité intérieure.
- **II.13** [La concurrence sans crainte](docs/langage/concurrence/) : fils d'exécution, canaux, `Mutex`, `Send` et `Sync`.
- **II.14** [La programmation asynchrone](docs/langage/asynchrone/) : `async` et `await`, les futures, l'exécuteur, et ce qu'ils coûtent.
- **II.15** [Modules, crates et visibilité](docs/langage/modules/) : l'arborescence d'un paquet, `pub`, la publication sur crates.io.
- **II.16** [Les macros](docs/langage/macros/) : déclaratives avec `macro_rules!`, procédurales, `derive`.
- **II.17** [`unsafe` et l'interface avec le C](docs/langage/ffi/) : ce que `unsafe` permet, ce qu'il promet, et la FFI.

### Partie III — La bibliothèque standard et l'écosystème

- **III.1** [Texte](docs/bibliotheque/texte/) : `String` et `&str`, UTF-8, formatage, `Display` et `Debug`.
- **III.2** [Fichiers et flux](docs/bibliotheque/fichiers/) : `Read`, `Write`, `BufRead`, `std::fs` et `std::path`.
- **III.3** [Le temps](docs/bibliotheque/temps/) : `std::time`, et les dates et fuseaux avec jiff ou chrono.
- **III.4** [Sérialisation](docs/bibliotheque/serialisation/) : serde, JSON, et les attributs qui adaptent un format.
- **III.5** [Tokio](docs/bibliotheque/tokio/) : l'exécuteur asynchrone de référence, tâches, canaux, délais et annulation.
- **III.6** [HTTP](docs/bibliotheque/http/) : un client avec reqwest, un serveur avec axum.
- **III.7** [Journalisation et traces](docs/bibliotheque/traces/) : tracing, ses spans et ses abonnés.
- **III.8** [Les tests](docs/bibliotheque/tests/) : tests unitaires, d'intégration et de documentation, proptest, criterion, testcontainers.
- **III.9** [Tour d'horizon](docs/bibliotheque/horizon/) : uuid, rand, regex, clap, sqlx, rayon.

### Partie IV — L'évolution de Rust

- **IV.1** [De Rust 1.0 à l'édition 2018](docs/evolution/stabilite/) : la promesse de stabilité, le rythme de six semaines, l'opérateur `?`.
- **IV.2** [L'édition 2018](docs/evolution/edition-2018/) : le nouveau système de modules, les durées de vie non lexicales, `async` et `await`.
- **IV.3** [L'édition 2021](docs/evolution/edition-2021/) : les génériques constants, les types associés génériques, `let else`.
- **IV.4** [L'édition 2024](docs/evolution/edition-2024/) : `async` dans les closures, la capture des durées de vie, `unsafe extern`.
- **IV.5** [De Rust 1.86 à Rust 1.100](docs/evolution/versions/) : ce qu'ont apporté les versions publiées depuis l'édition 2024.

### Partie V — Approfondissements

- **V.1** [Rust idiomatique](docs/approfondissements/idiomatique/) : nouveau type, constructeur, état encodé dans le type, `From` et `Into`, anti-motifs.
- **V.2** [Concurrence en pratique](docs/approfondissements/concurrence-pratique/) : rayon, canaux crossbeam, tâches Tokio, sémaphores, arrêt propre.
- **V.3** [Une API web complète](docs/approfondissements/api-complete/) : axum, un contrat OpenAPI, validation, erreurs, tests.
- **V.4** [Accès aux données](docs/approfondissements/acces-donnees/) : sqlx et ses requêtes vérifiées à la compilation, migrations, testcontainers.
- **V.5** [Architecture hexagonale](docs/approfondissements/hexagonale/) : domaine, ports en traits, adaptateurs, chaque cercle testé séparément.
- **V.6** [Sécurité](docs/approfondissements/securite/) : OpenID Connect et JWT, TLS avec rustls, secrets, mots de passe, audit des dépendances.
- **V.7** [Observabilité](docs/approfondissements/observabilite/) : traces, métriques et journaux reliés par OpenTelemetry.
- **V.8** [Profilage et performance](docs/approfondissements/profilage/) : mesurer avec criterion, profiler, et corriger étape par étape.
- **V.9** [Les coulisses de Rust](docs/approfondissements/coulisses/) : représentation mémoire, niches, tables virtuelles, MIR et vérificateur d'emprunts.
- **V.10** [gRPC](docs/approfondissements/grpc/) : un contrat protobuf servi par tonic.
- **V.11** [Temps réel](docs/approfondissements/temps-reel/) : Server-Sent Events et WebSocket avec axum.
- **V.12** [Architecture événementielle](docs/approfondissements/evenementiel/) : une saga de commande sur NATS, sans double écriture ni doublon.
- **V.13** [CI/CD](docs/approfondissements/cicd/) : clippy, cargo-deny, cargo-audit, compilation croisée, images de conteneurs.
- **V.14** [Kubernetes](docs/approfondissements/kubernetes/) : un opérateur avec kube-rs.
- **V.15** [WebAssembly et embarqué](docs/approfondissements/wasm-embarque/) : Rust dans le navigateur, wasmtime, et Embassy sur microcontrôleur.
- **V.16** [Rust et l'IA](docs/approfondissements/ia/) : exécuter un modèle de langage en local, chercher par le sens, écrire un serveur MCP.
- **V.17** [Organiser un projet](docs/approfondissements/organisation/) : où ranger quoi, quand découper en crates, les conventions d'un espace de travail.
- **V.18** [Rust et les autres langages](docs/approfondissements/langages/) : Python avec PyO3, C et C++, et Go.

### Partie VI — Exercices corrigés

- **VI.1** [Variables, mutabilité et types](docs/exercices/langage/variables/) : trois exercices du chapitre II.1.
- **VI.2** [Expressions et contrôle de flux](docs/exercices/langage/expressions/) : trois exercices du chapitre II.2.
- **VI.3** [La possession](docs/exercices/langage/possession/) : trois exercices du chapitre II.3.
- **VI.4** [Les emprunts](docs/exercices/langage/emprunts/) : trois exercices du chapitre II.4.
- **VI.5** [Les durées de vie](docs/exercices/langage/durees-de-vie/) : trois exercices du chapitre II.5.
- **VI.6** [Structures, énumérations et filtrage par motif](docs/exercices/langage/enumerations/) : trois exercices du chapitre II.6.
- **VI.7** [La gestion des erreurs](docs/exercices/langage/erreurs/) : trois exercices du chapitre II.7.
- **VI.8** [Les traits](docs/exercices/langage/traits/) : trois exercices du chapitre II.8.
- **VI.9** [Les génériques](docs/exercices/langage/generiques/) : trois exercices du chapitre II.9.
- **VI.10** [Closures et itérateurs](docs/exercices/langage/iterateurs/) : trois exercices du chapitre II.10.
- **VI.11** [Collections et chaînes](docs/exercices/langage/collections/) : trois exercices du chapitre II.11.
- **VI.12** [Les pointeurs intelligents](docs/exercices/langage/pointeurs/) : trois exercices du chapitre II.12.
- **VI.13** [La concurrence](docs/exercices/langage/concurrence/) : trois exercices du chapitre II.13.
- **VI.14** [La programmation asynchrone](docs/exercices/langage/asynchrone/) : trois exercices du chapitre II.14.
- **VI.15** [Modules et crates](docs/exercices/langage/modules/) : trois exercices du chapitre II.15.
- **VI.16** [Les macros](docs/exercices/langage/macros/) : trois exercices du chapitre II.16.
- **VI.17** [FFI, unsafe et Miri](docs/exercices/langage/ffi/) : trois exercices du chapitre II.17.
- **VI.18** [Le texte](docs/exercices/bibliotheque/texte/) : trois exercices du chapitre III.1.
- **VI.19** [Fichiers et flux](docs/exercices/bibliotheque/fichiers/) : trois exercices du chapitre III.2.
- **VI.20** [Le temps](docs/exercices/bibliotheque/temps/) : trois exercices du chapitre III.3.
- **VI.21** [La sérialisation](docs/exercices/bibliotheque/serialisation/) : trois exercices du chapitre III.4.
- **VI.22** [Tokio](docs/exercices/bibliotheque/tokio/) : trois exercices du chapitre III.5.
- **VI.23** [HTTP](docs/exercices/bibliotheque/http/) : trois exercices du chapitre III.6.
- **VI.24** [Les traces](docs/exercices/bibliotheque/traces/) : trois exercices du chapitre III.7.
- **VI.25** [Les tests](docs/exercices/bibliotheque/tests/) : trois exercices du chapitre III.8.
- **VI.26** [Tour d'horizon](docs/exercices/bibliotheque/horizon/) : trois exercices du chapitre III.9.

### Annexes

- **A** [Aide-mémoire](docs/annexes/aide-memoire/) : la syntaxe et les commandes de Rust sur quelques pages.
- **B** [Glossaire](docs/annexes/glossaire/) : les termes anglais de l'écosystème Rust et leur traduction dans ce livre.

Chaque partie s'ouvre aussi depuis la [liste des chapitres](docs/).
Le sommaire est toujours visible dans la marge de gauche : un clic sur une
partie l'ouvre, et les liens en bas de page mènent au chapitre précédent ou
suivant.
