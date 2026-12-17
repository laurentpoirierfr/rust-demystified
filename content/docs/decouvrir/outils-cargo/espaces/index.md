---
title: "I.6.3 Fonctionnalités et espaces de travail"
weight: 3
---

# I.6.3 Fonctionnalités et espaces de travail

## Une fonctionnalité optionnelle

La comptabilité voudrait le rapport en JSON, pour son tableur. L'export a
besoin de `serde_json`, que la plupart des utilisateurs de `noyau` n'ont pas à
compiler. Il devient une **fonctionnalité** (*feature*) : une partie
optionnelle du paquet, que l'utilisateur active s'il en a besoin
([`noyau/Cargo.toml`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/outils-cargo/noyau/Cargo.toml)) :

```toml
[dependencies]
rust_decimal.workspace = true
serde_json = { workspace = true, optional = true }

[features]
# L'export JSON est optionnel : sans lui, serde_json n'est pas compilé.
json = ["dep:serde_json"]
```

Dans le code, `#[cfg(feature = "json")]` n'inclut la fonction que si la
fonctionnalité est active :

```rust
#[cfg(feature = "json")]
pub fn en_json(&self) -> String {
    // …
}
```

Le programme `rapport` déclare sa propre fonctionnalité `json`, qui active
celle de `noyau` (`json = ["noyau/json"]`). Le script
[`demo.sh`](../construire/demo.sh) le lance sans, puis avec. Sortie :
[`resultats.txt`](resultats.txt).

```text
== 7. une fonctionnalité optionnelle : json
-- cargo run -q --release -p rapport -- 1000 --json
rapport a été compilé sans la fonctionnalité « json »
(code de sortie : 2)
-- cargo run -q --release -p rapport --features json -- 1000 --json
{"commandes":1000,"par_categorie":{"accessoire":"5953.60","café":"14146.80","matériel":"45351.80","thé":"9626.30"},"total":"75078.50"}
```

Les montants sont des chaînes, `"5953.60"`, et non des nombres JSON :
beaucoup de lecteurs JSON les liraient en flottants, et l'erreur du
[chapitre I.5](../../premier-programme/programme/) reviendrait.

```text
== 8. cargo tree, sans puis avec json
-- cargo tree -p rapport
rapport v0.1.0 (~/projets/outils-cargo/rapport)
└── noyau v0.1.0 (~/projets/outils-cargo/noyau)
    └── rust_decimal v1.43.0
…
-- cargo tree -p rapport --features json
rapport v0.1.0 (~/projets/outils-cargo/rapport)
└── noyau v0.1.0 (~/projets/outils-cargo/noyau)
    ├── rust_decimal v1.43.0
…
    └── serde_json v1.0.157
        ├── itoa v1.0.19
        ├── memchr v2.8.4
        ├── serde_core v1.0.230
        └── zmij v1.0.23
```

Avec la fonctionnalité, quatre paquets de plus sont compilés. Sans elle, ils
n'existent pas pour le compilateur.

> [!WARNING]
> Une fonctionnalité doit **ajouter**, jamais retirer ni changer un
> comportement. Quand deux paquets d'un même programme dépendent de `noyau`,
> l'un avec `json` et l'autre sans, Cargo ne compile `noyau` qu'une fois, avec
> l'union des fonctionnalités demandées. Une fonctionnalité `sans-json`, ou
> qui changerait le format d'une fonction existante, casserait l'autre
> paquet.

## L'espace de travail

Un **espace de travail** (*workspace*) regroupe plusieurs paquets qui
évoluent ensemble. Le `Cargo.toml` de sa racine
([`exemples/outils-cargo/Cargo.toml`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/outils-cargo/Cargo.toml))
les liste, et déclare une fois ce qu'ils partagent :

```toml
[workspace]
resolver = "3"
members = ["noyau", "rapport"]

[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.100"
license = "MIT"
publish = false

[workspace.dependencies]
rust_decimal = "1.43.0"
serde_json = "1.0"
noyau = { path = "noyau" }
```

Chaque paquet reprend ces valeurs par `version.workspace = true` ou
`rust_decimal.workspace = true` : une version de dépendance se change à un
seul endroit, et deux paquets ne peuvent pas en utiliser deux différentes par
mégarde. `rapport` dépend de `noyau` par son chemin, sans publication.

```text
== 9. l'espace de travail
-- à la racine : Cargo.lock Cargo.toml noyau rapport target 
-- dans noyau/ et rapport/ : Cargo.toml src 
-- Cargo.lock : 54 paquets verrouillés, un seul fichier pour les deux paquets
-- cargo test --workspace
     Running unittests src/lib.rs (target/debug/build/noyau/…/out/noyau-…)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src/main.rs (target/debug/build/rapport/…/out/rapport-…)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests noyau
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
-- cargo build -p noyau
   compilés : arrayvec v0.7.9 autocfg v1.5.2 noyau v0.1.0 num-traits v0.2.19 rust_decimal v1.43.0 serde v1.0.230 serde_core v1.0.230
```

- **Un seul `Cargo.lock`** à la racine : les deux paquets utilisent les mêmes
  versions de toutes leurs dépendances.
- **Un seul `target/`** : une dépendance commune n'est compilée qu'une fois.
- **`--workspace`** agit sur tous les paquets ; **`-p noyau`** sur un seul,
  et seulement sur ce dont il a besoin : ni `rapport`, ni `serde_json`.

Les exemples de ce livre forment eux-mêmes un espace de travail, un paquet
par chapitre, dans [`exemples/Cargo.toml`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/Cargo.toml).
Celui de ce chapitre en est exclu (`exclude`), parce qu'il est lui-même un
espace de travail, avec son propre `Cargo.lock`.

## Ce qu'il faut retenir du chapitre

- **Une commande pour tout.** `cargo check`, `build`, `run`, `test`, `doc`,
  `fmt` et `clippy` : les mêmes dans tous les projets Rust.
- **`cargo check` pendant l'écriture, `--release` pour mesurer.** Le profil
  `dev` produit un programme six fois plus lent ici, et parfois bien plus.
- **Un profil se règle dans `Cargo.toml`.** LTO, une unité de génération de
  code et `strip` : un tiers de taille en moins, 10 % de vitesse en plus, une
  compilation deux fois plus longue.
- **`fmt`, `clippy` et `doc` relisent le code.** Avec `-D warnings` en
  intégration continue, ils ne laissent passer ni mise en forme divergente,
  ni maladresse connue, ni lien mort dans la documentation.
- **Une fonctionnalité ajoute, et ne retire jamais.** Elle évite de compiler
  ce que l'utilisateur n'emploie pas.
- **Un espace de travail partage un `Cargo.lock`, un `target/` et des
  versions déclarées une fois.** `-p` vise un paquet, `--workspace` tous.
