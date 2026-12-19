---
title: "V.17.1 Une crate"
weight: 1
---

# V.17.1 Une crate

## L'arborescence que Cargo comprend seul

Un `Cargo.toml` de projet ne liste presque jamais ses cibles : Cargo les
**découvre** d'après l'emplacement des fichiers. Sortie du script
[`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- organisation/monolithe : les fichiers
   Cargo.toml
   examples/panier.rs
   src/api.rs
   src/bin/import.rs
   src/catalogue.rs
   src/lib.rs
   src/main.rs
   src/panier.rs
   tests/http.rs
-- cargo metadata : les cibles que Cargo a trouvées seul
   lib      boutique   src/lib.rs
   bin      boutique   src/main.rs
   bin      import     src/bin/import.rs
   example  panier     examples/panier.rs
   test     http       tests/http.rs
```

| Emplacement | Ce que c'est | Lancé par |
|---|---|---|
| `src/lib.rs` | la bibliothèque : tout le code utile | les autres cibles |
| `src/main.rs` | le programme principal, du nom du paquet | `cargo run` |
| `src/bin/*.rs` | d'autres programmes | `cargo run --bin import` |
| `tests/*.rs` | tests d'intégration, une crate chacun | `cargo test` |
| `examples/*.rs` | exemples d'utilisation, compilés par les tests | `cargo run --example panier` |
| `benches/*.rs` | mesures de performance (chapitre V.8) | `cargo bench` |

Suivre ces emplacements, c'est être lisible par n'importe quel développeur
Rust, et par les outils (rust-analyzer, docs.rs, cargo-nextest) sans
configuration. Un `[[bin]]` ou un `path =` dans `Cargo.toml` est
presque toujours le signe d'une arborescence qui s'écarte sans raison.

## Un `main.rs` mince

Le programme ne fait qu'assembler : lire la configuration, construire,
lancer ([`src/main.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/organisation/monolithe/src/main.rs)) :

```rust
#[tokio::main]
async fn main() -> std::io::Result<()> {
    let adresse = std::env::var("ADRESSE").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let ecoute = tokio::net::TcpListener::bind(&adresse).await?;
    axum::serve(ecoute, boutique::api::routeur()).await
}
```

Tout le reste est dans `lib.rs`, et c'est ce qui le rend **testable** :
un test d'intégration, un exemple, un second programme ou un banc de
mesure ne peuvent utiliser que la bibliothèque, jamais `main.rs`. Le
programme `import` et l'exemple `panier` réutilisent le même code, par
`use boutique::...`, comme le ferait une autre équipe.

## Des modules par fonctionnalité

```rust
pub mod api;
mod catalogue;
mod panier;

pub use catalogue::{Produit, Reference, ReferenceInvalide};
pub use panier::{Ligne, Panier};
```

Les modules suivent le **métier** (`catalogue`, `panier`, `api`), pas
les couches techniques (`models`, `services`, `utils`). Une
modification du panier touche `panier.rs` et ses tests, au lieu d'un
fichier dans chacun de trois dossiers. Un module `utils` ou `common`
est un tiroir où le code s'entasse : chaque fonction y a sa place dans un
module qui porte un nom du métier.

Quand un module grossit, il devient un dossier : `panier.rs` reste le
point d'entrée, et ses sous-modules vont dans `panier/`
(`panier/remise.rs`, `panier/ligne.rs`). Depuis l'édition 2018, c'est
la forme recommandée ; `panier/mod.rs` marche encore, mais fait des
onglets tous nommés `mod.rs` dans l'éditeur.

## L'API publique est un choix

Les modules `catalogue` et `panier` sont **privés**, et leurs types sont
**réexportés** à la racine : l'utilisateur écrit `boutique::Panier`, sans
connaître l'arborescence, qu'on reste libre de réorganiser. Un test
d'intégration est une crate à part : il ne voit que cette API.

```text
-- un test d’intégration qui touche un module privé
   error[E0603]: module `panier` is private
    --> tests/interdit.rs:3:23
   note: the module `panier` is defined here
    --> src/lib.rs:6:1
```

C'est voulu : les tests d'intégration (`tests/`) vérifient ce que voit
un utilisateur ; les tests unitaires (`#[cfg(test)] mod tests` dans le
fichier même) vérifient les détails, comme la fonction privée
`prix_ligne` du panier.
