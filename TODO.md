# Chapitres à rédiger

Ce livre présente Rust dans son ensemble : le langage, ses outils, sa
bibliothèque standard, son écosystème et son évolution. Il reprend le plan de
*Golang Demystified* (`~/Projects/golang-demystified`), au format du skill
`livre-technique` : chaque chapitre a une introduction (`_index.md` : fil
rouge, résultats clés, plan) et **trois pages**, du problème vers la solution,
la dernière se terminant par « Ce qu'il faut retenir du chapitre ».

Parties : `content/docs/decouvrir/` (I), `langage/` (II), `bibliotheque/`
(III), `evolution/` (IV), `approfondissements/` (V), `exercices/` (VI) et
`annexes/`. Numérotation par partie, stable : chapitres II.3, pages II.3.2,
annexes A, B… Un nouveau chapitre prend le numéro suivant dans sa partie ;
aucun autre ne change.

**Fil rouge** : la boutique en ligne (client, panier, commande, lignes,
produit, stock, paiement, entrepôt, e-mails), écrite en Rust. Chaque chapitre
choisit une situation de la boutique et la suit du problème à la solution.

**Démonstrations** : un paquet Cargo par chapitre dans `exemples/<sujet>/`,
membre de l'espace de travail `exemples/Cargo.toml`, lancé par le `demo.sh` de
la page ; sortie recopiée dans `resultats.txt`. Graine fixe pour tout tirage
aléatoire. Un programme qui **ne compile pas** est une démonstration à part
entière : publier le message d'erreur de `rustc` tel quel.

Ce fichier n'est pas publié (il est hors de `content/`). Cocher un chapitre
quand il est fusionné dans `develop`. Schémas en SVG, à côté de la page qui les
utilise, avec un style clair et un style sombre.

Légende : `[ ]` à faire, `[~]` en cours, `[x]` fait.

## En cours

- [~] **Mise en place du livre**
  - [x] Site Hugo et thème hugo-book au style de basic-knowledge
  - [x] Couverture SVG (`static/couverture.svg`) : le crabe sous le projecteur,
    une valeur, son propriétaire et un emprunt
  - [x] Livre PDF (modèle `pdf/` du skill), `Makefile`, workflow GitHub Pages
  - [x] Licence : contenu en CC BY-NC-ND 4.0, code en MIT
  - [x] Préface avec le plan prévu, sept parties vides
  - [x] Dépôt git, `git flow init`, dépôt GitHub, GitHub Pages
  - [x] Espace de travail Cargo `exemples/` (`rust-version = "1.100"`,
    édition choisie par paquet)
  - [ ] Intégration continue des exemples : `cargo fmt --check`,
    `cargo clippy -- -D warnings`, `cargo test`
  - [ ] `verifie.sh` du skill : vérifier aussi les exemples Rust
    (aujourd'hui, seul `go vet` sur `go.work`) ; en attendant, `make exemples`

## À faire

### Partie I — Découvrir Rust

### Partie II — Le langage


### Partie III — La bibliothèque standard et l'écosystème


### Partie IV — L'évolution de Rust


### Partie V — Approfondissements


### Partie VI — Exercices corrigés

- [x] Trois exercices par chapitre des parties II et III, solutions testées
  dans `exemples/exercices/`, sommaire dans la partie VI

### Annexes


### Plus tard

- [ ] Diapositives Marp, comme pour *Golang Demystified*
- [ ] Aide-mémoire en PDF séparé
- [ ] Chapitre « Rust pour les développeurs Java, Python ou JavaScript »

## Fait

- [x] **I.1 Introduction** (`content/docs/decouvrir/introduction/`,
  `exemples/introduction/`)
  - [x] Fil rouge : le panier qui grandit, le dernier moulin
  - [x] I.1.1 Le bug que personne ne voit : 70 % (Microsoft, Chromium), le
    panier en C++ (AddressSanitizer) et en Go
  - [x] I.1.2 Le compilateur comme relecteur : E0499, la règle des emprunts,
    le dernier moulin et `Mutex`
  - [x] I.1.3 Stabilité, éditions et versions : `gen` en 2021 et 2024,
    paquet 2024 et bibliothèque 2015 dans le même programme
  - [x] Relecture, puis fusion dans `develop`
- [x] **I.2 Les grands projets écrits en Rust**
  (`content/docs/decouvrir/projets-rust/`)
  - [x] Fil rouge : une commande de bout en bout, du téléphone au serveur
  - [x] I.2.1 Les systèmes : Android (76 % → 24 %), Linux, Windows, Chrome
    (Skrifa), Firefox
  - [x] I.2.2 L'infrastructure : Pingora, Firecracker, Discord, bases de
    données ; la part de l'architecture dans les gains
  - [x] I.2.3 Les outils du développeur : uv et ruff ; démonstration
    `uv venv` contre `python3 -m venv`
  - [x] Relecture, puis fusion dans `develop`
- [x] **I.3 Go et Rust** (`content/docs/decouvrir/go-et-rust/`,
  `exemples/go-et-rust/`)
  - [x] Fil rouge : le cache de paniers, l'agrégation du soir
  - [x] I.3.1 Deux façons de rendre la mémoire : `delete` et `GOGC`, `remove`
    et `Drop`
  - [x] I.3.2 La même mesure : compilation, taille, agrégation, cache (trois
    essais chacun)
  - [x] I.3.3 Comment choisir : grille de critères, grille par service
  - [x] Relecture, puis fusion dans `develop`
- [x] **I.4 Installation** (`content/docs/decouvrir/installation/`,
  `exemples/installation/`)
  - [x] Fil rouge : le poste du nouvel arrivant
  - [x] I.4.1 rustup et les chaînes d'outils : installation minimale dans un
    conteneur Debian, profils, composants, canaux
  - [x] I.4.2 Fixer la version d'un projet : `rust-toolchain.toml`,
    `rust-version`, ordre de priorité
  - [x] I.4.3 Cibles et éditeur : binaire statique musl, rust-analyzer
  - [x] Relecture, puis fusion dans `develop`
- [x] **I.5 Premier programme** (`content/docs/decouvrir/premier-programme/`,
  `exemples/premier-programme/`)
  - [x] Fil rouge : l'outil `panier`, qui calcule le total d'un panier
  - [x] I.5.1 Un paquet et un programme : `cargo new`, `lib.rs` et `main.rs`,
    le total faux en `f64`
  - [x] I.5.2 Tester : unitaires, intégration, documentation ; le test qui
    échoue
  - [x] I.5.3 Une dépendance : `cargo add rust_decimal`, `Cargo.lock`,
    `cargo tree`, le bug corrigé
  - [x] Relecture, puis fusion dans `develop`
- [x] **I.6 Cargo et ses outils** (`content/docs/decouvrir/outils-cargo/`,
  `exemples/outils-cargo/`)
  - [x] Fil rouge : `noyau` et `rapport`, un espace de travail, le chiffre
    d'affaires de 2 000 000 commandes
  - [x] I.6.1 Construire : check, dev, release, profil distribution mesurés,
    recompilation incrémentale
  - [x] I.6.2 La qualité du code : fmt, clippy, doc sur un brouillon
  - [x] I.6.3 Fonctionnalités et espaces de travail : `json`, `cargo tree`,
    `-p` et `--workspace`
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.1 Variables, mutabilité et types** (`content/docs/langage/variables/`,
  `exemples/variables/`)
  - [x] Fil rouge : le dernier moulin, un `u32` qui déborde
  - [x] II.1.1 Les liaisons : `let`, `mut`, masquage, `const` et `static`
  - [x] II.1.2 Les types et l'inférence : scalaires, composés, `as`,
    `TryFrom`, `From`
  - [x] II.1.3 Le débordement : dev, release, `checked_`, coût mesuré
    d'`overflow-checks`
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.2 Expressions et contrôle de flux** (`content/docs/langage/expressions/`,
  `exemples/expressions/`)
  - [x] Fil rouge : la grille des frais de port, le paiement réessayé
  - [x] II.2.1 Tout est expression : blocs, `if`, le point-virgule
  - [x] II.2.2 `match` : tuples, intervalles, gardes, exhaustivité
  - [x] II.2.3 Les boucles : `loop` et `break` valeur, étiquettes, `for`
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.3 La possession** (`content/docs/langage/possession/`,
  `exemples/possession/`)
  - [x] Fil rouge : le panier devient une commande, la réservation de stock
  - [x] II.3.1 Un seul propriétaire : pile et tas, déplacement, E0382
  - [x] II.3.2 `Copy` et `Clone` : E0204, coût mesuré du clonage
  - [x] II.3.3 `Drop` : ordre de libération, `drop()`, panique et `abort`
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.4 Les emprunts** (`content/docs/langage/emprunts/`,
  `exemples/emprunts/`)
  - [x] Fil rouge : le stock partagé par huit fils d'exécution
  - [x] II.4.1 Lire et modifier sans prendre : `&T`, `&mut T`, référence rendue
  - [x] II.4.2 La règle des emprunts : E0502, E0499, fin d'un emprunt
  - [x] II.4.3 Le data race : Go (résultat faux, `-race`) et Rust (E0499, atomique)
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.5 Les durées de vie** (`content/docs/langage/durees-de-vie/`,
  `exemples/durees-de-vie/`)
  - [x] Fil rouge : la ligne qui survit à la commande, l'import sans copie
  - [x] II.5.1 Une référence qui survit : E0597, E0515
  - [x] II.5.2 Les annotations : `'a`, E0106, élision
  - [x] II.5.3 Les structures qui empruntent, et `'static` : allocations
    comptées, E0373
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.6 Structures, énumérations et filtrage par motif**
  (`content/docs/langage/enumerations/`, `exemples/enumerations/`)
  - [x] Fil rouge : l'état d'une commande, booléens contre énumération
  - [x] II.6.1 Les structures : méthodes, nouveau type `Centimes`, E0308
  - [x] II.6.2 Les énumérations : états impossibles (E0063), transitions,
    tailles en mémoire
  - [x] II.6.3 Le filtrage par motif : liaisons, `@`, `let … else`, E0004
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.7 La gestion des erreurs** (`content/docs/langage/erreurs/`)
  - [x] Fil rouge : la commande qui échoue de quatre façons
  - [x] II.7.1 `Result` ou panique : `expect`, `Result` ignoré
  - [x] II.7.2 Propager avec `?` : `From`, sources, E0277
  - [x] II.7.3 thiserror et anyhow : 48 lignes contre 15, contexte
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.8 Les traits** (`content/docs/langage/traits/`)
  - [x] Fil rouge : carte, virement, bon d'achat, paiement en plusieurs fois
  - [x] II.8.1 Définir et implémenter : méthodes par défaut, E0046, orphelin E0117
  - [x] II.8.2 `dyn` ou générique : 10 millions d'appels mesurés, E0038
  - [x] II.8.3 Les traits standard : `derive`, `Eq` et `Ord` refusés aux flottants
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.9 Les génériques** (`content/docs/langage/generiques/`)
  - [x] Fil rouge : un dépôt pour produits et clients, identifiants typés
  - [x] II.9.1 Fonctions et types génériques : E0369
  - [x] II.9.2 Contraintes, `where`, types fantômes : E0277, E0308
  - [x] II.9.3 La monomorphisation : 60 types, taille et temps de compilation mesurés
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.10 Closures et itérateurs** (`content/docs/langage/iterateurs/`)
  - [x] Fil rouge : chiffre d'affaires par catégorie, ventes remboursées exclues
  - [x] II.10.1 Les fermetures : `Fn`, `FnMut`, `FnOnce`, `move`, E0507
  - [x] II.10.2 Des itérateurs paresseux : adaptateurs, consommateurs, `fold`
  - [x] II.10.3 Boucle ou itérateurs : temps égal, 49 instructions chacun
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.11 Collections et chaînes** (`content/docs/langage/collections/`)
  - [x] Fil rouge : le catalogue, ses références, catégories et noms accentués
  - [x] II.11.1 Le catalogue dans une `HashMap` : `entry`, ordre, E0502, recherches mesurées
  - [x] II.11.2 Les ordres de tri : stabilité, `then_with`, `Reverse`, octets et accents
  - [x] II.11.3 `String`, `&str` et UTF-8 : E0277, tranche coupée, allocations comptées
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.12 Les pointeurs intelligents** (`content/docs/langage/pointeurs/`)
  - [x] Fil rouge : l'arbre des catégories, Cuisine › Café › Moulins
  - [x] II.12.1 `Box` et les types récursifs : E0072, tailles
  - [x] II.12.2 `Rc` et `RefCell` : partage, E0594, emprunt qui panique, E0277
  - [x] II.12.3 Les cycles et `Weak` : 0 puis 300 000 catégories libérées sur 300 000
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.13 La concurrence** (`content/docs/langage/concurrence/`)
  - [x] Fil rouge : le dernier moulin, 8 clients en même temps
  - [x] II.13.1 Lancer des threads : `move`, E0373, `scope`, `split_at_mut`
  - [x] II.13.2 Partager l'état : `Arc`, `Mutex`, E0594, condition de course, `Send` et `Sync`
  - [x] II.13.3 Canaux et compteurs : `mpsc`, E0382, quatre compteurs mesurés
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.14 La programmation asynchrone** (`content/docs/langage/asynchrone/`)
  - [x] Fil rouge : mille e-mails de confirmation après une vente flash
  - [x] II.14.1 Des futures paresseuses : `poll`, `Waker`, exécuteur minimal, E0728
  - [x] II.14.2 Combiner les futures : boucle d'`await`, `JoinSet`, `join!`, `select!`
  - [x] II.14.3 Threads ou tâches : 10 000 attentes mesurées, verrou à travers un `.await`
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.15 Modules et crates** (`content/docs/langage/modules/`)
  - [x] Fil rouge : le noyau de la boutique, une bibliothèque pour plusieurs équipes
  - [x] II.15.1 Modules et visibilité : fichiers, champs privés E0616, module privé E0603
  - [x] II.15.2 Crates, tests et fonctionnalités : `pub(crate)` depuis une autre crate, prélude, doc-tests
  - [x] II.15.3 Publier : métadonnées, `cargo package`, SemVer
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.16 Les macros** (`content/docs/langage/macros/`)
  - [x] Fil rouge : un catalogue de test et une fiche client qui masque la carte
  - [x] II.16.1 Les macros déclaratives : `catalogue!`, tests générés, récursion, hygiène
  - [x] II.16.2 Une macro procédurale : `#[derive(Fiche)]`, erreur sur mesure, coût de `syn`
  - [x] II.16.3 Voir l'expansion : 39 lignes devenues 93, `cargo expand`
  - [x] Relecture, puis fusion dans `develop`
- [x] **II.17 FFI, unsafe et Miri** (`content/docs/langage/ffi/`)
  - [x] Fil rouge : la bibliothèque C de taxes de la comptabilité
  - [x] II.17.1 Appeler la bibliothèque C : `build.rs`, `unsafe extern`, E0133, coût d'un appel
  - [x] II.17.2 Écrire du code `unsafe` : `separer_mut`, `SAFETY`, `get_unchecked` mesuré
  - [x] II.17.3 Miri : quatre défauts, une branche supprimée par l'optimiseur
  - [x] Relecture, puis fusion dans `develop`
- [x] **III.1 Le texte** (`content/docs/bibliotheque/texte/`)
  - [x] Fil rouge : les libellés de produits, saisis, importés, copiés-collés
  - [x] III.1.1 Caractères, graphèmes, normalisation : deux « Café », `from_utf8`, la casse
  - [x] III.1.2 Formater : options, `f.pad`, aligner avec `unicode-width`
  - [x] III.1.3 Construire un texte : 100 018 allocations contre 1, slugs
  - [x] Relecture, puis fusion dans `develop`
- [x] **III.2 Fichiers et flux** (`content/docs/bibliotheque/fichiers/`)
  - [x] Fil rouge : le catalogue CSV d'un million de lignes déposé chaque nuit
  - [x] III.2.1 Lire : d'un coup ou ligne à ligne, mémoire et appels `read` mesurés
  - [x] III.2.2 Écrire : 8 111 110 `write` sans tampon, 4 249 avec, `flush`
  - [x] III.2.3 Chemins et erreurs : `Path`, E0308, erreurs avec fichier et ligne
  - [x] Relecture, puis fusion dans `develop`
- [x] **III.3 Le temps** (`content/docs/bibliotheque/temps/`)
  - [x] Fil rouge : « commandez avant 14 h, livré en 2 jours ouvrés »
  - [x] III.3.1 Deux horloges : `Instant`, `SystemTime`, `Duration`, E0308
  - [x] III.3.2 La date de livraison : dates civiles, fériés, heure limite à Paris
  - [x] III.3.3 Fuseaux et heure d'été : `Gap`, `Fold`, + 1 jour contre + 24 h
  - [x] Relecture, puis fusion dans `develop`
- [x] **III.4 La sérialisation** (`content/docs/bibliotheque/serialisation/`)
  - [x] Fil rouge : la commande envoyée au service de facturation
  - [x] III.4.1 La commande en JSON : attributs, erreurs avec position, E0277
  - [x] III.4.2 Les énumérations : externe, interne, adjacente, sans étiquette
  - [x] III.4.3 Montants exacts et débit : f64 contre centimes et `Decimal`, emprunt mesuré
  - [x] Relecture, puis fusion dans `develop`
- [x] **III.5 Tokio** (`content/docs/bibliotheque/tokio/`)
  - [x] Fil rouge : le service de préparation de l'entrepôt
  - [x] III.5.1 Des tâches qui ne bloquent pas : battements perdus, `spawn_blocking`, `Rc` refusé
  - [x] III.5.2 Canaux et délais : `mpsc` borné, `oneshot`, `watch`, `timeout`
  - [x] III.5.3 L'arrêt propre : SIGINT et SIGTERM, `CancellationToken`, `TaskTracker`, délai de grâce
  - [x] Relecture, puis fusion dans `develop`
- [x] **III.6 HTTP** (`content/docs/bibliotheque/http/`)
  - [x] Fil rouge : exposer le catalogue, appeler la banque
  - [x] III.6.1 Le catalogue avec axum : routes, extracteurs, `IntoResponse`, statuts
  - [x] III.6.2 Appeler le paiement avec reqwest : délai, tentatives, idempotence, annulation du gestionnaire
  - [x] III.6.3 Sous charge : débit et latences, un client partagé contre un client par requête
  - [x] Relecture, puis fusion dans `develop`
- [x] **III.7 Les traces** (`content/docs/bibliotheque/traces/`)
  - [x] Fil rouge : retrouver toutes les lignes d'une commande, sans données personnelles
  - [x] III.7.1 Des événements structurés : niveaux, cibles, filtres, JSON, coût
  - [x] III.7.2 Les spans d'une commande : `#[instrument]`, futurs concurrents, couche des durées
  - [x] III.7.3 Pas de données sensibles : fuite par `Debug`, `skip_all`, `Secret<T>` et E0277
  - [x] Relecture, puis fusion dans `develop`
- [x] **III.8 Les tests** (`content/docs/bibliotheque/tests/`)
  - [x] Fil rouge : le total du panier, juste sur tous les exemples
  - [x] III.8.1 Tests unitaires et doctests : tables de cas, seuils des deux côtés
  - [x] III.8.2 Des propriétés plutôt que des exemples : oracle, réduction, valeurs extrêmes, debug contre release
  - [x] III.8.3 Une vraie base, et un banc d'essai : testcontainers et PostgreSQL 18, criterion
  - [x] Relecture, puis fusion dans `develop`
- [x] **III.9 Tour d'horizon** (`content/docs/bibliotheque/horizon/`)
  - [x] Fil rouge : l'outillage de la boutique
  - [x] III.9.1 clap, uuid et regex : ligne de commande typée, v7 triable, ReDoS évité
  - [x] III.9.2 sqlx et PostgreSQL : lignes typées, paramètres liés, transaction et `for update`
  - [x] III.9.3 rand et rayon : graine fixe, `par_iter` mesuré, et quand il ne paie pas
  - [x] Relecture, puis fusion dans `develop`
- [x] **IV.1 De Rust 1.0 à l'édition 2018** (`content/docs/evolution/stabilite/`)
  - [x] Fil rouge : le code de 2015 de la boutique, onze ans plus tard
  - [x] IV.1.1 La promesse de stabilité : même programme avec 1.0.0 et 1.100.1, `overflowing_literals`
  - [x] IV.1.2 Le train de six semaines : 42,1 jours par version, E0554 sur stable, nightly
  - [x] IV.1.3 L'opérateur ? : 1.12 contre 1.13, `try!`, `r#try`, les éditions
  - [x] Relecture, puis fusion dans `develop`
- [x] **IV.2 L'édition 2018** (`content/docs/evolution/edition-2018/`)
  - [x] Fil rouge : la crate de 2015 de la boutique passe en 2018
  - [x] IV.2.1 Les chemins et la migration : E0432, `cargo fix --edition`, `r#async`
  - [x] IV.2.2 Les durées de vie non lexicales : 4 erreurs avec Rust 1.31 en 2015, aucune en 2018
  - [x] IV.2.3 async et await : E0658 avec 1.38, accepté par 1.39, E0670 en 2015
  - [x] Relecture, puis fusion dans `develop`
- [x] **IV.3 L'édition 2021** (`content/docs/evolution/edition-2021/`)
  - [x] Fil rouge : la crate de 2018 passe en 2021, puis adopte les nouveautés
  - [x] IV.3.1 L'édition 2021 : `Vec<&i32>` contre `Vec<i32>`, captures disjointes, `dyn` et `..=`
  - [x] IV.3.2 Les génériques constants : 33 éléments refusés par 1.46, `Palette<const N>` avec 1.51
  - [x] IV.3.3 let else et les types associés génériques : E0658 avec 1.64, acceptés par 1.65
  - [x] Relecture, puis fusion dans `develop`
- [x] **IV.4 L'édition 2024** (`content/docs/evolution/edition-2024/`)
  - [x] Fil rouge : la crate de 2021 passe en 2024
  - [x] IV.4.1 unsafe là où il faut : `unsafe extern`, `#[unsafe(no_mangle)]`, `set_var`, le verrou du `if let`
  - [x] IV.4.2 La capture des durées de vie : E0700 en 2021, E0502 en 2024, `use<>`
  - [x] IV.4.3 Closures async et let chaînés : Rust 1.85, Rust 1.88 en 2024 seulement
  - [x] Relecture, puis fusion dans `develop`
- [x] **IV.5 De Rust 1.86 à Rust 1.100** (`content/docs/evolution/versions/`)
  - [x] Fil rouge : rattraper quinze versions depuis Rust 1.85
  - [x] IV.5.1 Quinze versions mesurées : 183 fonctionnalités de bibliothèque, 15 du langage sondées
  - [x] IV.5.2 Le langage : remontée de trait (1.86), gardes `if let` (1.95), type `!` (1.100)
  - [x] IV.5.3 La bibliothèque : absente, instable, stable ; `DropGuard`, API des allocateurs
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.1 Rust idiomatique** (`content/docs/approfondissements/idiomatique/`)
  - [x] Fil rouge : les règles de la commande dans les types
  - [x] V.1.1 Des nouveaux types : coût nul, `prix + quantite` refusé, `TryFrom`, conversions
  - [x] V.1.2 L'état dans le type : `Commande<Panier>` sans `expedier`, constructeur de livraison
  - [x] V.1.3 La relecture : 832 lints, 9 anti-motifs dont 7 corrigés par `clippy --fix`, grille de relecture
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.2 Concurrence en pratique** (`content/docs/approfondissements/concurrence-pratique/`)
  - [x] Fil rouge : le calcul nocturne, la préparation, le paiement
  - [x] V.2.1 Répartir un calcul inégal : tranches × 1,8, `par_iter` × 2,6, `with_max_len(1)` × 5,9
  - [x] V.2.2 Des canaux entre threads : mpsc partagé 4 fois plus lent que crossbeam, contre-pression, `select!`
  - [x] V.2.3 Limiter les appels simultanés : `Semaphore(8)` 0 refus contre 92, guide de choix
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.3 Une API web complète** (`content/docs/approfondissements/api-complete/`)
  - [x] Fil rouge : le catalogue ouvert aux revendeurs
  - [x] V.3.1 Le contrat tiré du code : utoipa 6, `routes!`, règles métier dans `#[schema]`
  - [x] V.3.2 Des réponses d'erreur : 422 avec 4 champs, RFC 9457, extracteur `Corps` dérivé de `Json`
  - [x] V.3.3 Les tests : `oneshot`, contrat publié comparé au code, 6 différences nommées
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.4 Accès aux données** (`content/docs/approfondissements/acces-donnees/`)
  - [x] Fil rouge : le schéma qui bouge
  - [x] V.4.1 Requêtes vérifiées : 4 refus à la compilation, cache `.sqlx` et schéma périmé
  - [x] V.4.2 Migrations : `migrate!`, somme de contrôle, migration ratée annulée, étendre puis contracter
  - [x] V.4.3 Une base par test : `#[sqlx::test]`, fixtures, 20 clients pour le dernier moulin
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.5 Architecture hexagonale** (`content/docs/approfondissements/hexagonale/`)
  - [x] Fil rouge : passer une commande, quels que soient l'entrée et le stockage
  - [x] V.5.1 Un domaine sans dépendance : crate vide de dépendances, E0432, ports en traits, tests sans exécuteur
  - [x] V.5.2 Deux jeux d'adaptateurs : mémoire et PostgreSQL derrière HTTP, 7 lignes identiques
  - [x] V.5.3 Les tests de contrat : une suite par port, le faux naïf repéré
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.6 Sécurité** (`content/docs/approfondissements/securite/`)
  - [x] Fil rouge : les comptes clients, l'identité déléguée et le paiement
  - [x] V.6.1 Mots de passe et secrets : 46 essais/s en Argon2id contre 2,6 millions en SHA-256, `secrecy`
  - [x] V.6.2 Des jetons signés : JWKS, 7 jetons refusés (aud, exp, alg none, confusion HS256), 401 et 403
  - [x] V.6.3 TLS et dépendances : rustls, X25519MLKEM768, 4 refus de certificat, `cargo audit`
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.7 Observabilité** (`content/docs/approfondissements/observabilite/`)
  - [x] Fil rouge : la fiche produit lente, vitrine et stock
  - [x] V.7.1 Des traces distribuées : 5 spans sur deux services, 301 ms en base sur 310, trace coupée sans `traceparent`
  - [x] V.7.2 Des métriques : compteur et histogramme RED, 12 séries par route contre 2 400 par chemin
  - [x] V.7.3 Des journaux reliés aux traces : JSON avec `trace_id`, un grep sur deux services, spans perdus sans `shutdown()`
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.8 Profilage** (`content/docs/approfondissements/profilage/`)
  - [x] Fil rouge : la recherche dans un catalogue de 50 000 produits
  - [x] V.8.1 Où passe le temps : pprof, graphe de flammes, `to_lowercase` à 80 %, fonctions intégrées
  - [x] V.8.2 Les allocations : dhat, 200 078 allocations ramenées à 16
  - [x] V.8.3 Profils de compilation et banc d'essai : dev, release, LTO, criterion 58,9 ms contre 5,8 ms
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.9 Les coulisses** (`content/docs/approfondissements/coulisses/`)
  - [x] Fil rouge : une ligne de commande, l'état d'une commande, les moyens de paiement
  - [x] V.9.1 La disposition en mémoire : 16 octets contre 24 en `repr(C)`, niches, `-Zprint-type-sizes`
  - [x] V.9.2 Pointeurs larges et vtables : 5 entrées lues, un appel dynamique fait à la main, conversion vers un trait parent
  - [x] V.9.3 Le MIR et le vérificateur d'emprunts : `?` désucré, NLL, le cache accepté par Polonius
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.10 gRPC** (`content/docs/approfondissements/grpc/`)
  - [x] Fil rouge : le service de stock interne, consulté, suivi et réservé
  - [x] V.10.1 Le contrat et le format binaire : `.proto`, protox, 15 octets contre 60 en JSON
  - [x] V.10.2 Appels unaires et flux : statuts, délai de 100 ms propagé, Suivre et Reserver en même temps
  - [x] V.10.3 Faire évoluer le contrat : champ ajouté et renommé compatibles, type changé refusé, numéro changé silencieux
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.11 Temps réel** (`content/docs/approfondissements/temps-reel/`)
  - [x] Fil rouge : le suivi de commande en direct, sans rater d'étape
  - [x] V.11.1 Server-Sent Events : flux texte brut, reprise des événements 4 et 5 après une coupure
  - [x] V.11.2 WebSocket : 101 Switching Protocols, suivre et oublier en cours de connexion
  - [x] V.11.3 Diffuser à beaucoup de clients : 1 000 connexions, 9 ms médianes, `Lagged(24)`
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.12 Événementiel** (`content/docs/approfondissements/evenementiel/`)
  - [x] Fil rouge : la saga de commande entre trois services
  - [x] V.12.1 NATS et JetStream : au plus une fois contre flux persistant, relivraison, `Nats-Msg-Id`
  - [x] V.12.2 Une saga chorégraphiée : 3 commandes, 9 événements, stock rendu par compensation, outbox
  - [x] V.12.3 Au moins une fois, donc idempotent : 480 au lieu de 490, puis 490 avec les identifiants traités
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.13 CI/CD** (`content/docs/approfondissements/cicd/`)
  - [x] Fil rouge : le service de santé, de la CI à l'image
  - [x] V.13.1 Le pipeline : fmt, clippy, tests, deny ; 8,5 s à froid, 0,3 s avec le cache
  - [x] V.13.2 La politique des dépendances : 7 erreurs cargo-deny, exceptions motivées, 34 doublons
  - [x] V.13.3 Compilation croisée et images : ARM64 avec rust-lld, C impossible sans compilateur, 80 Mo contre 1,9 Mo, SIGTERM
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.14 Kubernetes** (`content/docs/approfondissements/kubernetes/`)
  - [x] Fil rouge : un opérateur pour la vitrine, dans un cluster minikube jetable
  - [x] V.14.1 Le client : 409 sur une version périmée, conflit nommé en application côté serveur
  - [x] V.14.2 Une ressource Vitrine : CRD générée par `CustomResource`, 50 répliques refusées (422)
  - [x] V.14.3 L'opérateur : réconciliation idempotente, dérive annulée, Deployment recréé, ownerReferences
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.15 Wasm et embarqué** (`content/docs/approfondissements/wasm-embarque/`)
  - [x] Fil rouge : la règle de promotion partagée, et la balance connectée de l'entrepôt
  - [x] V.15.1 Un module WebAssembly : 4,6 Ko sans std, wasm-bindgen et `.d.ts` générés
  - [x] V.15.2 wasmtime, un bac à sable : 27 ns par appel, boucle, gigaoctet et panique arrêtés
  - [x] V.15.3 Une balance sans système d'exploitation : `no_std` testé sur le PC, Embassy, 4,8 Ko de flash et 508 octets de RAM
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.16 Rust et l'IA** (`content/docs/approfondissements/ia/`)
  - [x] Fil rouge : un assistant pour la boutique, modèles publics sur le processeur
  - [x] V.16.1 Un modèle de langage : jetons, boucle de génération, 6 jetons par seconde, un prix inventé
  - [x] V.16.2 Chercher par le sens : plongements e5 en trois tailles, 3, 2 et 4 sur 6 contre 1 par mots
  - [x] V.16.3 Un serveur MCP : rmcp, JSON-RPC à la main, agent local, la règle de stock dans le serveur
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.17 Organiser un projet** (`content/docs/approfondissements/organisation/`)
  - [x] Fil rouge : la même boutique en une crate et en espace de travail
  - [x] V.17.1 Une crate : cibles découvertes par Cargo, `main.rs` mince, modules par métier, E0603 depuis `tests/`
  - [x] V.17.2 Un espace de travail : quand découper, 48 paquets contre 8, 8,2 s contre 3,4 s, incrémental inchangé
  - [x] V.17.3 Les conventions : `[workspace.package]`, dépendances et lints hérités, `cargo xtask architecture`, liste à reprendre
  - [x] Relecture, puis fusion dans `develop`
- [x] **V.18 Rust et les autres langages** (`content/docs/approfondissements/langages/`)
  - [x] Fil rouge : les règles de prix, écrites une fois, appelées par quatre langages
  - [x] V.18.1 Python avec PyO3 : module abi3, exceptions, 68 ns par appel, 14 ns par élément sans copie
  - [x] V.18.2 C et C++ : en-tête cbindgen, 1,9 ns par appel, fuite de 192 octets, cxx et son refus
  - [x] V.18.3 Go avec cgo : 34 ns par appel contre 1,8 ns, appeler par lots, choisir
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.1 Variables, mutabilité et types** (`content/docs/exercices/langage/variables/`)
  - [x] VI.1.1 La quantité venue de l'entrepôt : `TryFrom` plutôt que `as`
  - [x] VI.1.2 Le total qui déborde : `checked_` et `saturating_`
  - [x] VI.1.3 Nettoyer une saisie : E0384 et le masquage
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.2 Expressions et contrôle de flux** (`content/docs/exercices/langage/expressions/`)
  - [x] VI.2.1 Les frais de port : `if` expression, point-virgule, E0308
  - [x] VI.2.2 Le choix du transporteur : `match` sur un tuple, intervalles, gardes
  - [x] VI.2.3 Le premier créneau libre : boucles imbriquées, `break` étiqueté avec une valeur
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.3 La possession** (`content/docs/exercices/langage/possession/`)
  - [x] VI.3.1 La commande confirmée puis archivée : déplacement, E0382, emprunt
  - [x] VI.3.2 Copier ou cloner : `Copy`, `Clone`, `derive`
  - [x] VI.3.3 La réservation qui se rend seule : `Drop`, `self` consommé, panique
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.4 Les emprunts** (`content/docs/exercices/langage/emprunts/`)
  - [x] VI.4.1 Un cadeau dans le panier : `&` et `&mut`, E0502
  - [x] VI.4.2 La ligne la plus chère : référence rendue, `iter_mut`
  - [x] VI.4.3 Le transfert entre entrepôts : E0499, `get_disjoint_mut`
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.5 Les durées de vie** (`content/docs/exercices/langage/durees-de-vie/`)
  - [x] VI.5.1 Le libellé qui ne survit pas : E0515, rendre par valeur
  - [x] VI.5.2 Deux descriptions, une référence : `'a`, E0106, élision
  - [x] VI.5.3 L'import sans copie : structure avec `'a`, `split`, `filter_map`
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.6 Structures, énumérations et filtrage par motif** (`content/docs/exercices/langage/enumerations/`)
  - [x] VI.6.1 Centimes et quantités : types enveloppes, `Display`, E0308
  - [x] VI.6.2 L'état d'une commande : énumération à données, transitions, `matches!`, `if let`
  - [x] VI.6.3 Le code promo : `let … else`, `@`, motifs alternatifs
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.7 La gestion des erreurs** (`content/docs/exercices/langage/erreurs/`)
  - [x] VI.7.1 Un prix illisible : énumération d'erreurs, `Display`, `Error`, `#[must_use]`
  - [x] VI.7.2 Propager sans perdre la cause : `?`, `From`, `source()`
  - [x] VI.7.3 Avec thiserror : `#[derive(Error)]`, `#[error]`, `#[source]`
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.8 Les traits** (`content/docs/exercices/langage/traits/`)
  - [x] VI.8.1 Les moyens de paiement : trait, méthodes par défaut
  - [x] VI.8.2 Le reçu, en texte ou en CSV : `dyn Trait`, E0038, `&mut dyn Write`
  - [x] VI.8.3 Un produit bien élevé : `derive`, `Display`, `Ord`, `Hash`, `From`
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.9 Les génériques** (`content/docs/exercices/langage/generiques/`)
  - [x] VI.9.1 Le plus petit, pour tout type : fonction générique, E0369, `PartialOrd`
  - [x] VI.9.2 Un dépôt générique : `struct Depot<T>`, `impl<T: Display>`, constante associée
  - [x] VI.9.3 Des identifiants qu'on ne mélange pas : `PhantomData`, implémentations à la main
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.10 Les closures et les itérateurs** (`content/docs/exercices/langage/iterateurs/`)
  - [x] VI.10.1 Le chiffre d'affaires d'une catégorie : `filter`, `map`, `sum`, `collect`
  - [x] VI.10.2 Le premier produit disponible : paresse, `find`, closure en paramètre
  - [x] VI.10.3 Les créneaux de livraison : `impl Iterator`, `type Item`, `next`
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.11 Les collections** (`content/docs/exercices/langage/collections/`)
  - [x] VI.11.1 Les ventes par catégorie : `HashMap`, `entry`, `BTreeMap`
  - [x] VI.11.2 Les commandes les plus urgentes : `BinaryHeap`, `Reverse`, ordre dérivé
  - [x] VI.11.3 Ce qui manque à l'entrepôt : `BTreeSet`, différence, intersection
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.12 Les pointeurs intelligents** (`content/docs/exercices/langage/pointeurs/`)
  - [x] VI.12.1 Les règles de port offert : `Box`, type récursif, E0072
  - [x] VI.12.2 Un stock, deux paniers : `Rc`, `RefCell`, `try_borrow_mut`
  - [x] VI.12.3 L'arbre des catégories : `Weak`, `upgrade`, comptes de références
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.13 La concurrence** (`content/docs/exercices/langage/concurrence/`)
  - [x] VI.13.1 Le total en parallèle : `thread::scope`, E0521, `chunks`
  - [x] VI.13.2 Le dernier moulin : `Arc<Mutex<_>>`, section critique
  - [x] VI.13.3 Les colis par canal : `mpsc`, émetteurs clonés, fermeture
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.14 La programmation asynchrone** (`content/docs/exercices/langage/asynchrone/`)
  - [x] VI.14.1 La fiche produit en un temps : `async fn`, `tokio::join!`, temps simulé
  - [x] VI.14.2 Le paiement trop lent : `timeout`, `?` sur un résultat imbriqué
  - [x] VI.14.3 Trois requêtes à la fois : `JoinSet`, `Semaphore`, futur non `Send`
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.15 Les modules et la visibilité** (`content/docs/exercices/langage/modules/`)
  - [x] VI.15.1 Le prix toujours valide : champ privé, E0451, constructeur
  - [x] VI.15.2 La façade de la boutique : `pub use`, `pub(super)`, modules privés
  - [x] VI.15.3 Le trait scellé : supertrait privé, E0603
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.16 Les macros** (`content/docs/exercices/langage/macros/`)
  - [x] VI.16.1 Le catalogue en table : `macro_rules!`, répétition, `#[macro_export]`
  - [x] VI.16.2 Les types d'unités : `$nom:ident`, génération de types
  - [x] VI.16.3 La règle qui se cite : `stringify!`, `concat!`, hygiène, E0425
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.17 FFI, unsafe et Miri** (`content/docs/exercices/langage/ffi/`)
  - [x] VI.17.1 L'enveloppe sûre : `unsafe`, E0133, `SAFETY`
  - [x] VI.17.2 `strlen` de la libc : `extern "C"`, `CString`, `NulError`
  - [x] VI.17.3 `qsort` et un rappel en Rust : `extern "C" fn`, pointeurs bruts, `c_void`
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.18 Le texte** (`content/docs/exercices/bibliotheque/texte/`)
  - [x] VI.18.1 Deux « Café » différents : NFC, `to_lowercase`, clé de comparaison
  - [x] VI.18.2 Le bon de préparation en colonnes : `unicode-width`, graphèmes, troncature
  - [x] VI.18.3 L'adresse web d'un produit : NFD, marques combinantes, `with_capacity`
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.19 Fichiers et flux** (`content/docs/exercices/bibliotheque/fichiers/`)
  - [x] VI.19.1 Le journal des commandes : `BufRead`, `read_line`, tampon réutilisé
  - [x] VI.19.2 L'export qui ne perd rien : `BufWriter`, `into_inner`, erreur au vidage
  - [x] VI.19.3 Le fichier et la ligne : `Path`, `PathBuf`, erreur avec contexte
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.20 Le temps** (`content/docs/exercices/bibliotheque/temps/`)
  - [x] VI.20.1 Le panier réservé quinze minutes : `Instant`, `Duration`, E0277, horloge injectée
  - [x] VI.20.2 Le délai de rétractation : `civil::Date`, `ToSpan`, jours ouvrés
  - [x] VI.20.3 La nuit du changement d'heure : `Zoned`, heure inexistante, `1.day()` et `24.hours()`
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.21 La sérialisation** (`content/docs/exercices/bibliotheque/serialisation/`)
  - [x] VI.21.1 La notification de paiement : `rename_all`, `default`, `deny_unknown_fields`
  - [x] VI.21.2 Le journal des événements : `tag`, `#[serde(other)]`, JSON par ligne
  - [x] VI.21.3 Un prix, deux écritures : `deserialize_with`, `untagged`, `de::Error::custom`
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.22 Tokio** (`content/docs/exercices/bibliotheque/tokio/`)
  - [x] VI.22.1 Le stock tenu par un acteur : `mpsc` borné, `oneshot`, poignée clonable
  - [x] VI.22.2 La remise du jour : `watch`, `changed`, `borrow_and_update`
  - [x] VI.22.3 L'arrêt propre du préparateur : `select!`, `biased`, délai de grâce
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.23 HTTP** (`content/docs/exercices/bibliotheque/http/`)
  - [x] VI.23.1 La fiche produit : `Router`, `Path`, `State`, `IntoResponse`
  - [x] VI.23.2 Ajouter une ligne au panier : extracteur `Json`, 415, 400, 422, 201
  - [x] VI.23.3 Réessayer, ou pas : politique de nouvelles tentatives, idempotence, `Retry-After`
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.24 Les traces** (`content/docs/exercices/bibliotheque/traces/`)
  - [x] VI.24.1 Le refus de paiement : `info!`, `warn!`, champs, texte et JSON
  - [x] VI.24.2 Le contexte de la commande : `#[instrument]`, `skip`, `fields`
  - [x] VI.24.3 Le numéro de carte : `Debug` masqué, `#[instrument]` sans `skip`
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.25 Les tests** (`content/docs/exercices/bibliotheque/tests/`)
  - [x] VI.25.1 Les frais de port : table de cas, bornes, message d'échec
  - [x] VI.25.2 La remise répartie : proptest, propriétés, valeurs extrêmes
  - [x] VI.25.3 Les e-mails de confirmation : trait injecté, doublure de test, panne simulée
  - [x] Relecture, puis fusion dans `develop`
- [x] **VI.26 Tour d'horizon** (`content/docs/exercices/bibliotheque/horizon/`)
  - [x] VI.26.1 L'outil d'import des tarifs : clap `derive`, `ValueEnum`, `try_parse_from`
  - [x] VI.26.2 Les numéros dans les messages : `Regex`, groupes nommés, `LazyLock`, `replace_all`
  - [x] VI.26.3 Des commandes de test, en parallèle : `StdRng`, graine, `par_iter`
  - [x] Relecture, puis fusion dans `develop`
- [x] **A Aide-mémoire** (`content/docs/annexes/aide-memoire/`)
  - [x] A.1 La syntaxe : variables, fonctions, structures, énumérations, boucles, fermetures, traits, erreurs, modules
  - [x] A.2 Les idiomes : conversions, texte, `Option` et `Result`, itérateurs, possession, quel pointeur choisir
  - [x] A.3 Les commandes : rustup, cargo, qualité, sécurité et publication, avec le chapitre de chacune
  - [x] Relecture, puis fusion dans `develop`
- [x] **B Glossaire** (`content/docs/annexes/glossaire/`)
  - [x] B.1 Le langage : possession, emprunts, types et filtrage, traits, génériques et macros
  - [x] B.2 La mémoire et la concurrence : pile et tas, pointeurs, threads, asynchrone, `unsafe`
  - [x] B.3 L'outillage et l'écosystème : Cargo, versions de Rust, tests, bibliothèques
  - [x] Relecture, puis fusion dans `develop`
