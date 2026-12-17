---
title: "II.15.3 Publier"
weight: 3
---

# II.15.3 Publier

## Ce que demande crates.io

Publier sur [crates.io](https://crates.io) demande quelques métadonnées dans
`Cargo.toml` : une description, une licence, et de préférence le dépôt, un
README, des mots-clés et des catégories
([`Cargo.toml`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/boutique-noyau/Cargo.toml)) :

```toml
[package]
name = "boutique-noyau"
version = "0.3.1"
edition = "2024"
rust-version.workspace = true
license.workspace = true
description = "Le noyau de la boutique du livre Rust démystifié : catalogue, panier, remises."
repository = "https://github.com/laurentpoirierfr/rust-demystified"
readme = "README.md"
keywords = ["exemple", "boutique", "livre"]
categories = ["development-tools"]
publish = false
exclude = ["refus/", "externe/"]
```

`publish = false` protège ici contre une publication par erreur : cette
crate est un exemple. Une publication est **définitive** : une version
publiée ne peut être ni modifiée ni supprimée, seulement retirée des
nouvelles résolutions (`cargo yank`). Les programmes qui en dépendent
déjà continuent de la télécharger.

## `cargo package` : ce qui partirait

`cargo package` prépare l'archive qui serait envoyée, et vérifie qu'elle
compile seule, hors du dépôt. Sortie du script
[`demo.sh`](../visibilite/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 3. publier
-- cargo package --list
   .cargo_vcs_info.json
   Cargo.lock
   Cargo.toml
   Cargo.toml.orig
   README.md
   src/bin/caisse.rs
   src/catalogue/mod.rs
   src/catalogue/produit.rs
   src/lib.rs
   src/panier.rs
   src/promotions.rs
   src/tarifs.rs
-- cargo package
Packaging boutique-noyau v0.3.1
Packaged 12 files, 6.7KiB (3.0KiB compressed)
Verifying boutique-noyau v0.3.1
Compiling boutique-noyau v0.3.1
Finished `dev` profile [unoptimized + debuginfo] target(s)
```

- Les dossiers `refus/` et `externe/`, exclus, ne partent pas.
- `Cargo.toml` est réécrit : les valeurs héritées de l'espace de travail
  (`license.workspace = true`) sont remplacées par leur valeur, car la
  crate publiée n'a plus d'espace de travail. L'original est gardé dans
  `Cargo.toml.orig`.
- `.cargo_vcs_info.json` garde l'identifiant du commit publié.
- La vérification recompile la crate depuis l'archive : un fichier oublié
  (un `include_str!` vers un fichier exclu) serait découvert ici.

Ensuite, `cargo publish` envoie l'archive, avec un jeton d'API créé sur
crates.io. La documentation est construite automatiquement sur
[docs.rs](https://docs.rs), à partir des commentaires `///` : les exemples
qu'on a testés deviennent la documentation qu'on lit.

## Les versions sémantiques

Cargo suppose que chaque crate suit la **gestion sémantique de version**
(*SemVer*) : une dépendance `boutique-noyau = "0.3.1"` accepte toute
version compatible, de 0.3.1 jusqu'à 0.4.0 exclue. Pour une version 1.0 ou
plus, `"1.2.0"` accepte tout jusqu'à 2.0.0 exclue. Cargo prend
automatiquement la plus récente compatible.

| Changement | Exemples | Version |
|---|---|---|
| correction sans changement d'API | un calcul faux corrigé | corrective : 0.3.1 → 0.3.2 |
| ajout compatible | une nouvelle fonction publique, une fonctionnalité | mineure : 1.2.0 → 1.3.0, ou 0.3 → 0.4 avant 1.0 |
| changement incompatible | un champ public renommé, un paramètre ajouté, un type public modifié | majeure : 1.x → 2.0 |

C'est là que la visibilité du début du chapitre paie. Le module `tarifs` et
le champ `prix` sont privés : on peut les réécrire dans une version
corrective. Le champ `nom` est public : le renommer impose une version
majeure, et des heures de travail à chaque utilisateur. L'outil
`cargo-semver-checks` compare l'API de deux versions et signale les
changements incompatibles avant la publication.

## Ce qu'il faut retenir du chapitre

- **Tout est privé par défaut** ; `pub` ouvre au parent, `pub(crate)` à la
  crate, et la visibilité est limitée par celle des modules parents (E0616,
  E0603).
- **Un champ privé force la construction par `new`**, qui garantit les
  invariants.
- **`pub use` sépare l'API de l'arbre des fichiers** ; un prélude regroupe
  l'essentiel.
- **Les tests vivent à côté du code** et voient le privé ; **les exemples
  de documentation sont compilés et exécutés**.
- **Les fonctionnalités ajoutent du code optionnel**, absent du binaire si
  on ne le demande pas.
- **`cargo package` montre ce qui partirait**, et vérifie que l'archive
  compile seule. Une version publiée est définitive.
- **SemVer** : ce qui est public est une promesse ; ce qui est privé peut
  changer à chaque version.
