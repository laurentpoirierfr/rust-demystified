---
title: "I.5.3 Une dépendance"
weight: 3
---

# I.5.3 Une dépendance

## `cargo add`

La bibliothèque standard de Rust n'a pas de type décimal. L'écosystème en a
plusieurs. `rust_decimal` représente un nombre par un entier de 96 bits et
une échelle (le nombre de chiffres après la virgule) : 10,10 y est
exactement 1010 avec une échelle de 2. Les paquets publiés s'appellent des
**crates**, et se trouvent sur [crates.io](https://crates.io).

```sh
cargo add rust_decimal@1.43.0
```

Le script [`demo.sh`](../programme/demo.sh) fixe la version, pour que la
démonstration se rejoue à l'identique. Sortie :
[`resultats.txt`](resultats.txt).

```text
== 4. cargo add rust_decimal@1.43.0
    Updating crates.io index
      Adding rust_decimal v1.43.0 to dependencies
             Features:
             + serde
             + std
             33 deactivated features
    Updating crates.io index
     Locking 52 packages to highest Rust 1.100.1 compatible versions
…
-- Cargo.toml, [dependencies]
[dependencies]
rust_decimal = "1.43.0"
```

Trois choses à lire dans cette sortie :

- les **fonctionnalités** (*features*) : une crate peut avoir des parties
  optionnelles. Ici, `serde` et `std` sont actives par défaut, 33 autres ne
  le sont pas ;
- **`Locking 52 packages to highest Rust 1.100.1 compatible versions`** : le
  résolveur choisit, pour chaque dépendance, la version la plus récente
  compatible avec la version de Rust du projet (voir `rust-version` au
  [chapitre I.4](../../installation/version/)) ;
- dans `Cargo.toml`, `"1.43.0"` ne veut pas dire « exactement 1.43.0 »,
  mais « 1.43.0 ou une version compatible » : n'importe quelle 1.x.y à partir
  de 1.43.0, selon le versionnage sémantique.

## `Cargo.lock` : la version exacte

Qui décide alors de la version exacte ? Le fichier **`Cargo.lock`**, écrit par
Cargo au premier calcul des dépendances. Il fige la version et la somme de
contrôle de chaque paquet. Les compilations suivantes réutilisent ces
versions, sur toutes les machines, jusqu'à un `cargo update` explicite.

```text
== 5. cargo tree
panier v0.1.0 (~/projets/panier)
└── rust_decimal v1.43.0
    ├── arrayvec v0.7.9
    ├── num-traits v0.2.19
    │   [build-dependencies]
    │   └── autocfg v1.5.2
    └── serde v1.0.230
        └── serde_core v1.0.230
-- Cargo.lock : 53 paquets verrouillés, dont
name = "rust_decimal"
version = "1.43.0"
```

`cargo tree` montre ce qui est vraiment compilé ici : six paquets. Le
`Cargo.lock`, lui, en verrouille 53, le projet compris. Il ne dépend ni des
fonctionnalités activées ni de la plateforme. Il fige aussi les dépendances
optionnelles et celles des autres systèmes (WebAssembly, Windows), pour
qu'activer une fonctionnalité plus tard ne change pas les versions des
autres paquets.

> [!TIP]
> Versionner `Cargo.lock`, pour un programme comme pour une bibliothèque :
> c'est la recommandation de Cargo depuis 2023. La compilation devient
> reproductible, et l'intégration continue teste exactement ce qui sera
> livré.

## Le bug corrigé

Dans la bibliothèque, seuls le type du prix et le calcul changent
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/premier-programme/src/lib.rs)) :

```rust
use rust_decimal::Decimal;
use std::str::FromStr;

pub struct Ligne {
    pub produit: String,
    pub quantite: u32,
    pub prix: Decimal,
}

pub fn total(lignes: &[Ligne]) -> Decimal {
    lignes.iter().map(|l| Decimal::from(l.quantite) * l.prix).sum()
}
```

Le prix se lit avec `Decimal::from_str(prix)` au lieu de `prix.parse()`.
Le programme et les tests ne changent pas.

```text
-- cargo test -q

running 2 tests
..
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
…
running 1 test
.
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
…
all doctests ran in 0.13s; merged doctests compilation took 0.13s
-- cargo run -q -- "Café en grains:3:10.10" "Filtre:1:0.20"
3 × Café en grains à 10.10 €
1 × Filtre à 0.20 €
total : 30.50 €
```

Tous les tests passent, test de documentation compris. Le total vaut
30,50 €. `Decimal` garde même l'échelle de la saisie, et affiche `10.10` là
où le `f64` affichait `10.1`.

## Ce qu'il faut retenir du chapitre

- **Un programme Rust est un paquet Cargo.** `Cargo.toml` le décrit, `src/`
  contient le code ; `cargo new`, `cargo run` et `cargo build --release`
  suffisent pour commencer.
- **Mettre le calcul dans `lib.rs`, et garder `main.rs` mince.** La
  bibliothèque se teste sans passer par la ligne de commande.
- **Les tests sont intégrés au langage.** Unitaires, d'intégration et de
  documentation se lancent tous avec `cargo test`.
- **Un montant ne se calcule pas en `f64`.** En centimes entiers, ou avec un
  type décimal comme `rust_decimal`.
- **`Cargo.toml` dit quelles versions sont acceptables, `Cargo.lock` fige
  celle qui est utilisée.** Les deux se versionnent.
