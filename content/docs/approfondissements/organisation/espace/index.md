---
title: "V.17.2 Un espace de travail"
weight: 2
---

# V.17.2 Un espace de travail

## Quand découper

Une crate est l'unité de compilation, de dépendances et de visibilité :
`pub(crate)` s'arrête à sa frontière. Découper en plusieurs crates se
justifie quand l'une de ces frontières sert :

- **des dépendances différentes** : le domaine n'a pas besoin d'axum ni de
  tokio ; une crate à part le garantit ;
- **une réutilisation** : une autre équipe, un outil, un module
  WebAssembly (chapitre V.15) veulent le domaine sans le reste ;
- **une frontière d'architecture** : le domaine et ses adaptateurs, comme
  au chapitre V.5 ;
- **un temps de compilation** devenu gênant, à mesurer d'abord (ci-dessous).

Découper « pour faire propre », avant d'avoir l'une de ces raisons, ajoute
des `Cargo.toml`, des versions et des `pub` sans rien gagner.

## L'arborescence

Sortie du script [`demo.sh`](../crate/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- organisation/espace : les fichiers
   .cargo/config.toml
   Cargo.toml
   crates/boutique-api/Cargo.toml
   crates/boutique-api/src/lib.rs
   crates/boutique-api/src/main.rs
   crates/boutique-api/tests/http.rs
   crates/boutique-domaine/Cargo.toml
   crates/boutique-domaine/src/catalogue.rs
   crates/boutique-domaine/src/lib.rs
   crates/boutique-domaine/src/panier.rs
   xtask/Cargo.toml
   xtask/src/main.rs
```

Un `Cargo.toml` racine **virtuel** (sans `[package]`), les crates dans
`crates/`, chacune nommée avec le préfixe du projet, et `xtask/` à
part pour les outils du projet. Le dossier porte le nom du paquet
(`crates/boutique-api` pour le paquet `boutique-api`, importé en Rust
comme `boutique_api`) : on trouve le code d'un paquet sans chercher. Les
fichiers des crates suivent la page précédente : `lib.rs`, un `main.rs`
mince, `tests/`. Cargo, rust-analyzer et Bevy sont organisés ainsi.

```toml
[workspace]
resolver = "3"
members = ["crates/*", "xtask"]
```

Un seul `Cargo.lock` et un seul `target/` pour tout l'espace : les
dépendances communes sont résolues et compilées une fois.

## Ce que le découpage change

```text
-- paquets compilés (dépendances normales, sans doublon)
   boutique            48
   boutique-domaine     8
   boutique-api        49
-- tester le domaine, depuis zéro
   monolithe : cargo test --lib                  8.2 s
   espace    : cargo test -p boutique-domaine    3.4 s
```

Pour tester le panier, le monolithe compile axum, hyper et tokio, que le
panier n'utilise pas : 48 paquets. La crate du domaine en compile 8 (elle
et serde). C'est 2,4 fois moins de temps sur une machine de CI qui part de
zéro, et l'écart grandit avec les dépendances du service (base de
données, client gRPC, observabilité).

## Ce qu'il ne change pas

```text
-- après une modification du service HTTP
   monolithe : 0.3 s, recompilé : boutique 
   espace    : 0.3 s, recompilé : boutique-api 
-- après une modification du panier
   monolithe : 0.3 s, recompilé : boutique 
   espace    : 0.3 s, recompilé : boutique-domaine boutique-api 
```

Sur un poste où tout est déjà compilé, aucune différence : la compilation
**incrémentale** de rustc ne refait que ce qui a changé, à l'intérieur
d'une crate aussi. Et modifier le domaine recompile les deux crates de
l'espace, puisque l'API en dépend. Découper ne fait gagner du temps
incrémental que sur de grosses crates (des dizaines de milliers de lignes),
quand rustc peut compiler en parallèle des crates indépendantes. Pour un
projet de cette taille, les vraies raisons sont ailleurs : les
dépendances, et les frontières.
