---
title: "V. Approfondissements"
bookCollapseSection: true
weight: 5
---

# Partie V — Approfondissements

Rust appliqué : une API web, l'accès aux données, l'architecture, la sécurité, l'observabilité, la performance, et Rust au-delà du serveur.

- **V.1** [Rust idiomatique](idiomatique/) : les règles dans les types :
  nouveaux types sans coût, `TryFrom` à l'entrée, état de la commande dans le
  type, constructeur, et ce que clippy signale et corrige, avec une grille de
  relecture.

- **V.2** [Concurrence en pratique](concurrence-pratique/) : trois goulots
  mesurés : un calcul inégal que des tranches fixes et rayon répartissent
  mal sans `with_max_len`, des canaux crossbeam à plusieurs consommateurs et
  bornés, un sémaphore Tokio devant un prestataire limité.

- **V.3** [Une API web complète](api-complete/) : le catalogue ouvert aux
  revendeurs : contrat OpenAPI tiré du code par utoipa, validation qui
  rassemble les erreurs, réponses *problem details* (RFC 9457), tests sans
  réseau et test du contrat publié.

- **V.4** [Accès aux données](acces-donnees/) : le schéma qui bouge :
  requêtes `query!` vérifiées à la compilation et le piège du cache `.sqlx`,
  migrations incluses dans le binaire, modifiées ou ratées, et une base
  neuve par test avec `#[sqlx::test]`.

- **V.5** [Architecture hexagonale](hexagonale/) : passer une commande : un
  domaine dans une crate sans dépendance, des ports en traits, des
  adaptateurs mémoire, PostgreSQL et HTTP interchangeables, et des tests de
  contrat qui empêchent les faux de mentir.

- **V.6** [Sécurité](securite/) : les comptes clients et le paiement :
  Argon2id contre SHA-256, secrets masqués, jetons JWT d'un fournisseur
  OpenID Connect et leurs attaques, TLS avec rustls et échange de clés
  post-quantique, `cargo audit`.

- **V.7** [Observabilité](observabilite/) : une fiche produit lente : traces
  distribuées entre deux services avec OpenTelemetry et Jaeger, propagation
  de `traceparent`, métriques RED et cardinalité, journaux JSON reliés aux
  traces, `shutdown()`.

- **V.8** [Profilage](profilage/) : la recherche dans le catalogue : profil
  par échantillonnage avec pprof et graphe de flammes, `to_lowercase` à 80
  %, allocations comptées avec dhat, profils de compilation et LTO,
  vérification avec criterion.

- **V.9** [Les coulisses](coulisses/) : les types de la boutique vus de
  l'intérieur : ordre des champs et `repr(C)`, niches, taille des enums,
  pointeurs larges et vtables lues à la main, MIR de l'opérateur `?`, NLL et
  Polonius.

- **V.10** [gRPC](grpc/) : le service de stock interne : contrat `.proto`
  compilé avec protox, message protobuf octet par octet, statuts, délai
  propagé, flux serveur et client avec tonic, évolution du contrat et numéro
  de champ définitif.

- **V.11** [Temps réel](temps-reel/) : le suivi de commande en direct :
  Server-Sent Events et reprise avec `Last-Event-ID`, WebSocket et
  abonnements dynamiques, diffusion à 1 000 clients et abonné trop lent.

- **V.12** [Événementiel](evenementiel/) : la saga de commande : NATS et
  JetStream, acquittements et dédoublonnage, saga chorégraphiée entre stock,
  paiement et commandes avec compensation, consommateur idempotent.

- **V.13** [CI/CD](cicd/) : livrer le service de santé : pipeline et cache,
  politique de dépendances cargo-deny (licence copyleft et failles trouvées,
  exceptions motivées), compilation croisée vers ARM64 avec rust-lld, image
  vide de 1,9 Mo, SIGTERM et processus 1.

- **V.14** [Kubernetes](kubernetes/) : un opérateur pour la vitrine : client
  kube-rs, concurrence optimiste et application côté serveur, ressource
  Vitrine générée depuis un type Rust et validée par le serveur d'API,
  boucle de réconciliation qui répare, ramasse-miettes.

- **V.15** [Wasm et embarqué](wasm-embarque/) : la règle de promotion et la
  balance de l'entrepôt : module WebAssembly `no_std`, wasm-bindgen et types
  TypeScript, wasmtime en bac à sable avec carburant et mémoire limités,
  micrologiciel Embassy de 4,8 Ko pour un RP2040.

- **V.16** [Rust et l'IA](ia/) : un assistant pour la boutique, tout en
  local : modèle de langage exécuté avec candle et ce qu'il invente,
  recherche par plongements évaluée sur des questions de clients, serveur
  MCP avec rmcp et agent qui appelle ses outils.

- **V.17** [Organiser un projet](organisation/) : la boutique grandit :
  arborescence découverte par Cargo, `main.rs` mince et modules par métier,
  API publique choisie, une crate contre un espace de travail mesurés,
  héritage des métadonnées et des lints, règle d'architecture vérifiée par
  `cargo xtask`.

- **V.18** [Rust et les autres langages](langages/) : les règles de prix
  écrites une fois et appelées par Python (PyO3, maturin), C (cbindgen), C++
  (cxx) et Go (cgo) : coût de la frontière mesuré, mémoire manuelle et fuite
  détectée, signature fausse refusée, et comment choisir entre bibliothèque,
  service et WebAssembly.

*Les chapitres suivants sont en cours de rédaction : voir la table des
matières prévue dans la [préface](../../).*
