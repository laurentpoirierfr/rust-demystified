# Rust Demystified

<p align="center">
  <a href="https://laurentpoirierfr.github.io/rust-demystified/rust-demystified.pdf"><img src="static/couverture.svg" alt="Couverture du livre" width="280"></a>
</p>

Un livre en français qui présente Rust dans son ensemble : le langage, ses
outils, sa bibliothèque standard, son écosystème et son évolution au fil des
versions. Édition Rust 1.100, édition 2024.

- 🌐 [Lire en ligne](https://laurentpoirierfr.github.io/rust-demystified/)
- 📄 [Télécharger le PDF](https://laurentpoirierfr.github.io/rust-demystified/rust-demystified.pdf)

Le livre est en cours de rédaction : le plan et l'avancement sont dans
[`TODO.md`](TODO.md).

## Organisation du dépôt

| Répertoire | Rôle |
|---|---|
| `content/` | Contenu du livre ([Hugo](https://gohugo.io), thème [hugo-book](https://github.com/alex-shpak/hugo-book)) : préface, parties, chapitres, schémas et scripts de démonstration |
| `exemples/` | Programmes Rust des démonstrations, un paquet par chapitre, réunis dans un espace de travail Cargo |
| `static/couverture.svg` | Couverture, en tête du menu et du PDF |
| `pdf/`, `config/pdf/`, `layouts/home.livre.html`, `assets/styles/livre.css` | Livre PDF au rendu du site ([Paged.js](https://pagedjs.org) et Chromium) |
| `.github/workflows/` | Publication du site et du PDF sur GitHub Pages |

## Prérequis

- Rust ≥ 1.100 (`rustup`)
- Hugo extended ≥ 0.150, et Go pour les modules Hugo
- Docker ou Podman, pour construire le PDF et pour les tests avec Testcontainers

## Commandes

```sh
make            # liste des cibles
make serve      # prévisualisation sur http://localhost:1313/rust-demystified/
make verifie    # construction, liens, numérotation, licence, historique
make exemples   # cargo fmt, clippy et test sur les exemples
make pdf        # public/rust-demystified.pdf
```

## Démonstrations

Chaque script s'exécute seul et écrit la sortie citée dans la page
(`./demo.sh > resultats.txt`).

| Chapitre | Script | Ce qu'il montre | Outils |
|---|---|---|---|
| I.1.1 | `content/docs/decouvrir/introduction/memoire/demo.sh` | le même bug de panier en C++ (avec et sans AddressSanitizer) et en Go | g++, Go |
| I.1.2 | `content/docs/decouvrir/introduction/compilateur/demo.sh` | les erreurs E0499 de `rustc`, puis les versions corrigées | Rust |
| I.1.3 | `content/docs/decouvrir/introduction/versions/demo.sh` | le même code en éditions 2021 et 2024, deux éditions dans un programme | Rust |
| I.2.3 | `content/docs/decouvrir/projets-rust/outils/demo.sh` | un environnement Python créé par `python3 -m venv` et par `uv venv`, mesuré | Python, uv |
| I.3.2 | `content/docs/decouvrir/go-et-rust/mesure/demo.sh` | les mêmes programmes en Go et en Rust : compilation, taille, durée, mémoire, latence | Go, Rust |
| I.4 | `content/docs/decouvrir/installation/rustup/demo.sh` | installer Rust dans un conteneur Debian, fixer la chaîne d'un projet, un binaire statique musl (écrit un `resultats.txt` par page) | Docker ou Podman, réseau |
| I.5 | `content/docs/decouvrir/premier-programme/programme/demo.sh` | de `cargo new` à `cargo add` : le total faux en `f64`, le test qui échoue, la correction par `rust_decimal` (un `resultats.txt` par page) | Rust, réseau |
| I.6 | `content/docs/decouvrir/outils-cargo/construire/demo.sh` | profils dev, release et distribution mesurés, fmt, clippy et doc sur un brouillon, fonctionnalité `json`, espace de travail (un `resultats.txt` par page) | Rust, réseau |
| II.1 | `content/docs/langage/variables/liaisons/demo.sh` | liaisons, inférence et conversions refusées ou surprenantes, le stock qui déborde en dev et en release, coût d'`overflow-checks` (un `resultats.txt` par page) | Rust |
| II.2 | `content/docs/langage/expressions/expressions/demo.sh` | frais de port par `match`, paiement réessayé par `loop`, entrepôts et étiquettes, et les refus du compilateur (un `resultats.txt` par page) | Rust |
| II.3 | `content/docs/langage/possession/proprietaire/demo.sh` | déplacement sans copie du tas, E0382 et E0204, coût d'un `clone()` de 100 000 lignes, `Drop` d'une réservation de stock, panique comprise (un `resultats.txt` par page) | Rust |
| II.4 | `content/docs/langage/emprunts/references/demo.sh` | emprunts `&` et `&mut`, E0502 et E0499, le stock partagé par huit fils d'exécution : data race en Go (résultat faux, `-race`), refusé puis corrigé en Rust (un `resultats.txt` par page) | Rust, Go |
| II.5 | `content/docs/langage/durees-de-vie/survie/demo.sh` | E0597, E0515, E0106 et E0373, l'import d'un million de lignes en empruntant ou en copiant (allocations comptées, temps) (un `resultats.txt` par page) | Rust |
| II.6 | `content/docs/langage/enumerations/structures/demo.sh` | l'état d'une commande avec des booléens puis une énumération, transitions refusées, tailles en mémoire, filtrage par motif, E0308, E0063 et E0004 (un `resultats.txt` par page) | Rust |
| II.7 | `content/docs/langage/erreurs/resultat/demo.sh` | panique, commandes qui échouent de quatre façons, `?` refusé, thiserror comparé à l'écriture à la main, anyhow et sa chaîne de causes (un `resultats.txt` par page) | Rust, réseau |
| II.8 | `content/docs/langage/traits/definir/demo.sh` | paiement en plusieurs moyens, coût des appels générique, `dyn` et énumération sur 10 millions de moyens, traits standard, refus E0046, E0117, E0038 et E0277 (un `resultats.txt` par page) | Rust |
| II.9 | `content/docs/langage/generiques/fonctions/demo.sh` | dépôt générique, contraintes refusées, identifiants typés, 60 types en générique ou en `dyn` : taille du binaire, compilation, copies (un `resultats.txt` par page) | Rust, binutils |
| II.10 | `content/docs/langage/iterateurs/fermetures/demo.sh` | fermetures et captures, paresse des itérateurs, chiffre d'affaires par catégorie, boucle contre itérateurs mesurés et comparés en assembleur (un `resultats.txt` par page) | Rust, Python 3 |
| II.11 | `content/docs/langage/collections/catalogue/demo.sh` | catalogue en `HashMap`, recherche par référence sur 100 à 1 000 000 de produits (parcours, dichotomie, SipHash, FNV, `BTreeMap`), tris, UTF-8 et allocations (un `resultats.txt` par page) | Rust |
| II.12 | `content/docs/langage/pointeurs/boite/demo.sh` | règles de promotion en `Box`, produit partagé en `Rc<RefCell>`, arbre de catégories qui fuit avec un parent `Rc` et non avec `Weak` (un `resultats.txt` par page) | Rust |
| II.13 | `content/docs/langage/concurrence/threads/demo.sh` | threads et `scope`, le dernier moulin acheté par 8 clients avec deux portées de verrou, canaux, 8 millions de ventes comptées de quatre façons (un `resultats.txt` par page) | Rust |
| II.14 | `content/docs/langage/asynchrone/futures/demo.sh` | futures paresseuses et exécuteur minimal, mille e-mails avec Tokio, `join!` et `select!`, 10 000 attentes en threads ou en tâches : temps et mémoire (un `resultats.txt` par page) | Rust, Linux |
| II.15 | `content/docs/langage/modules/visibilite/demo.sh` | arbre des modules, visibilité refusée dans la crate et depuis une autre crate, tests et exemples de documentation, fonctionnalité optionnelle, `cargo package` (un `resultats.txt` par page) | Rust |
| II.16 | `content/docs/langage/macros/declaratives/demo.sh` | `catalogue!`, `compte!`, `plus_port!`, dix tests générés, `#[derive(Fiche)]`, refus, compilation de `syn` mesurée, expansion (un `resultats.txt` par page) | Rust |
| II.17 | `content/docs/langage/ffi/appeler-c/demo.sh` | bibliothèque C appelée par une API sûre, coût des appels, `get_unchecked` mesuré, quatre défauts `unsafe` en release, en debug et sous Miri (un `resultats.txt` par page) | Rust, cc, Miri |
| III.1 | `content/docs/bibliotheque/texte/caracteres/demo.sh` | normalisation, graphèmes et casse, options de format et alignement, export CSV mesuré en allocations, slugs (un `resultats.txt` par page) | Rust |
| III.2 | `content/docs/bibliotheque/fichiers/lire/demo.sh` | écrire et relire un catalogue d'un million de lignes de plusieurs façons, temps, mémoire et appels système comptés par strace, chemins et erreurs d'import (un `resultats.txt` par page) | Rust, strace, Linux |
| III.3 | `content/docs/bibliotheque/temps/horloges/demo.sh` | horloges et durées, date de livraison en jours ouvrés depuis plusieurs fuseaux, changements d'heure (un `resultats.txt` par page) | Rust, tzdata |
| III.4 | `content/docs/bibliotheque/serialisation/json/demo.sh` | la commande en JSON et les erreurs de lecture, représentations des énumérations, montants exacts, 100 000 commandes écrites et relues avec allocations comptées (un `resultats.txt` par page) | Rust |
| III.5 | `content/docs/bibliotheque/tokio/taches/demo.sh` | appel bloquant contre `spawn_blocking`, chaîne de préparation avec canaux et délais, arrêt propre sur signaux envoyés par le script (un `resultats.txt` par page) | Rust, Linux |
| III.6 | `content/docs/bibliotheque/http/catalogue/demo.sh` | catalogue axum interrogé avec reqwest, paiement avec délais, tentatives et clé d'idempotence, débit et connexions sous charge, sur 127.0.0.1 (un `resultats.txt` par page) | Rust |
| III.7 | `content/docs/bibliotheque/traces/evenements/demo.sh` | événements filtrés en texte et en JSON et leur coût, spans de trois commandes concurrentes, fuite et protection des données sensibles (un `resultats.txt` par page) | Rust |
| III.8 | `content/docs/bibliotheque/tests/unitaires/demo.sh` | tests en table et doctests, propriétés proptest (échecs de la version naïve en debug et en release), PostgreSQL 18 par testcontainers, banc criterion (un `resultats.txt` par page) | Rust, Docker ou Podman |
| III.9 | `content/docs/bibliotheque/horizon/outils/demo.sh` | outil clap et identifiants uuid, regex comparée au moteur de Python, sqlx sur un PostgreSQL 18 jetable, rand et rayon (un `resultats.txt` par page) | Rust, python3, Podman ou Docker |
| IV.1 | `content/docs/evolution/stabilite/promesse/demo.sh` | programmes témoins compilés par Rust 1.0.0, 1.12.0, 1.13.0, stable et nightly, et calendrier des versions (un `resultats.txt` par page) | rustup |
| IV.2 | `content/docs/evolution/edition-2018/modules/demo.sh` | programmes témoins compilés par Rust 1.30, 1.31, 1.38, 1.39 et stable en éditions 2015 et 2018, migration par `cargo fix --edition` (un `resultats.txt` par page) | rustup |
| IV.3 | `content/docs/evolution/edition-2021/edition/demo.sh` | programmes témoins en éditions 2018 et 2021, et compilés par Rust 1.46, 1.47, 1.50, 1.51, 1.64 et 1.65 ; migration par `cargo fix --edition` (un `resultats.txt` par page) | rustup |
| IV.4 | `content/docs/evolution/edition-2024/edition/demo.sh` | programmes témoins en éditions 2021 et 2024, et compilés par Rust 1.84, 1.85, 1.87 et 1.88 ; migration par `cargo fix --edition` (un `resultats.txt` par page) | rustup |
| IV.5 | `content/docs/evolution/versions/mesure/demo.sh` | stabilisations comptées dans rust-src, sondes de nightly, témoins compilés par Rust 1.85 à 1.99 et stable (un `resultats.txt` par page) | rustup |
| V.1 | `content/docs/approfondissements/idiomatique/types/demo.sh` | nouveaux types, état dans le type, refus du compilateur, clippy et `clippy --fix` sur un programme d'anti-motifs (un `resultats.txt` par page) | cargo |
| V.2 | `content/docs/approfondissements/concurrence-pratique/repartition/demo.sh` | calcul inégal réparti par tranches et par rayon, canaux std et crossbeam, contre-pression, `select!`, sémaphore Tokio devant un prestataire simulé (un `resultats.txt` par page) | cargo |
| V.3 | `content/docs/approfondissements/api-complete/contrat/demo.sh` | contrat OpenAPI tiré du code, requêtes envoyées au routeur sans réseau, tests et test du contrat publié avec un champ renommé (un `resultats.txt` par page) | cargo, python3 |
| V.4 | `content/docs/approfondissements/acces-donnees/verifiees/demo.sh` | PostgreSQL 18 jetable, requêtes refusées par les macros de sqlx, compilation hors ligne, migrations modifiées ou ratées, tests `#[sqlx::test]` (un `resultats.txt` par page) | cargo, Podman ou Docker |
| V.5 | `content/docs/approfondissements/hexagonale/domaine/demo.sh` | dépendances du domaine, refus du compilateur, même scénario HTTP avec adaptateurs en mémoire et PostgreSQL 18, tests de contrat et faux naïf (un `resultats.txt` par page) | cargo, Podman ou Docker |
| V.6 | `content/docs/approfondissements/securite/mots-de-passe/demo.sh` | empreintes SHA-256 et Argon2id, jetons JWT d'un fournisseur simulé et attaques, connexions rustls acceptées et refusées, `cargo audit` (un `resultats.txt` par page) | cargo, cargo-audit, réseau |
| V.7 | `content/docs/approfondissements/observabilite/traces/demo.sh` | Jaeger 2 en conteneur, services vitrine et stock : traces, métriques Prometheus, journaux JSON (un `resultats.txt` par page) | cargo, curl, Podman ou Docker |
| V.8 | `content/docs/approfondissements/profilage/mesurer/demo.sh` | profils pprof et graphes de flammes, allocations dhat, profils de compilation, banc d'essai criterion (un `resultats.txt` par page) | cargo |
| V.9 | `content/docs/approfondissements/coulisses/memoire/demo.sh` | disposition des types, vtables, MIR, vérificateur d'emprunts et Polonius (un `resultats.txt` par page) | cargo, chaîne nightly |
| V.10 | `content/docs/approfondissements/grpc/contrat/demo.sh` | message protobuf face au JSON, serveur et client tonic en HTTP/2 local, évolution d'un message (un `resultats.txt` par page) | cargo |
| V.11 | `content/docs/approfondissements/temps-reel/sse/demo.sh` | client SSE et reprise, client WebSocket, diffusion à 1 000 clients (un `resultats.txt` par page) | cargo |
| V.12 | `content/docs/approfondissements/evenementiel/nats/demo.sh` | NATS 2.12 avec JetStream en conteneur : garanties de livraison, saga, idempotence (un `resultats.txt` par page) | cargo, Podman ou Docker |
| V.13 | `content/docs/approfondissements/cicd/pipeline/demo.sh` | compilation à froid et à chaud, cargo-deny avec deux politiques, compilation pour trois cibles, images Debian et vide (un `resultats.txt` par page) | cargo, cargo-deny, jq, cibles musl, Podman ou Docker, réseau |
| V.14 | `content/docs/approfondissements/kubernetes/client/demo.sh` | cluster minikube jetable : client, CRD, opérateur kube-rs (un `resultats.txt` par page) | cargo, minikube, Podman, cible musl |
| V.15 | `content/docs/approfondissements/wasm-embarque/module/demo.sh` | modules WebAssembly et wasm-bindgen, wasmtime et ses limites, balance `no_std` et micrologiciel Embassy (un `resultats.txt` par page) | cargo, cibles wasm32 et thumbv6m, wasm-bindgen-cli |
| V.16 | `content/docs/approfondissements/ia/modele/demo.sh` | modèle de langage, plongements et agent MCP en local avec candle et rmcp (un `resultats.txt` par page) | cargo, réseau au premier passage (4,7 Go de modèles) |
| V.17 | `content/docs/approfondissements/organisation/crate/demo.sh` | une crate contre un espace de travail : cibles, temps de compilation, lints hérités, `cargo xtask` (un `resultats.txt` par page) | cargo, jq, bc |
| V.18 | `content/docs/approfondissements/langages/python/demo.sh` | boutique-tarif appelée par Python, C, C++ et Go : coût d'un appel, fuite détectée, refus de cxx (un `resultats.txt` par page) | cargo, uv, Python 3.10+, gcc, g++, Go |
| VI.1 | `content/docs/exercices/langage/variables/quantite/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.2 | `content/docs/exercices/langage/expressions/frais/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.3 | `content/docs/exercices/langage/possession/envoi/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.4 | `content/docs/exercices/langage/emprunts/cadeau/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.5 | `content/docs/exercices/langage/durees-de-vie/libelle/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.6 | `content/docs/exercices/langage/enumerations/montants/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.7 | `content/docs/exercices/langage/erreurs/prix/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.8 | `content/docs/exercices/langage/traits/paiement/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.9 | `content/docs/exercices/langage/generiques/moins-cher/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.10 | `content/docs/exercices/langage/iterateurs/chaine/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.11 | `content/docs/exercices/langage/collections/regroupement/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.12 | `content/docs/exercices/langage/pointeurs/regles/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.13 | `content/docs/exercices/langage/concurrence/portees/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.14 | `content/docs/exercices/langage/asynchrone/ensemble/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.15 | `content/docs/exercices/langage/modules/encapsulation/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.16 | `content/docs/exercices/langage/macros/catalogue/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.17 | `content/docs/exercices/langage/ffi/enveloppe/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.18 | `content/docs/exercices/bibliotheque/texte/comparer/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.19 | `content/docs/exercices/bibliotheque/fichiers/lire/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.20 | `content/docs/exercices/bibliotheque/temps/expiration/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.21 | `content/docs/exercices/bibliotheque/serialisation/webhook/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.22 | `content/docs/exercices/bibliotheque/tokio/acteur/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.23 | `content/docs/exercices/bibliotheque/http/fiche/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.24 | `content/docs/exercices/bibliotheque/traces/evenements/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.25 | `content/docs/exercices/bibliotheque/tests/table/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| VI.26 | `content/docs/exercices/bibliotheque/horizon/ligne-de-commande/demo.sh` | tests des solutions et refus à corriger (un `resultats.txt` par exercice) | cargo |
| A | `content/docs/annexes/aide-memoire/syntaxe/demo.sh` | tests des extraits de l'aide-mémoire, versions des outils | cargo |
| B | `—` | pas de démonstration : chaque terme renvoie au chapitre qui le démontre | — |

## Soutenir

Ce livre est gratuit. S'il vous a été utile, vous pouvez offrir un café à
l'auteur : <https://buymeacoffee.com/laurentpoirierfr>.

<a href="https://buymeacoffee.com/laurentpoirierfr"><img src="static/soutenir/bmc_qr.png" alt="QR code vers buymeacoffee.com/laurentpoirierfr" width="160"></a>

## Licence

© 2026 Laurent Poirier. Le livre (textes, schémas, site, PDF) est sous licence
[CC BY-NC-ND 4.0](https://creativecommons.org/licenses/by-nc-nd/4.0/deed.fr) :
lecture et partage libres en citant l'auteur, mais **aucun usage commercial ni
version modifiée sans autorisation de l'auteur**. Le code est sous licence MIT.
Détails dans [`LICENSE.md`](LICENSE.md).
