---
title: "II.15.2 Crates, tests et fonctionnalités"
weight: 2
---

# II.15.2 Crates, tests et fonctionnalités

## `pub(crate)` : ouvert à la crate, fermé au monde

Le panier calcule la marge à partir du prix d'achat. Le champ `prix_achat`
doit donc être visible du module `panier`, voisin de `catalogue`, sans
devenir une promesse faite aux autres équipes. `pub(crate)` dit exactement
cela. Depuis une autre crate, compilée contre la bibliothèque, le champ est
privé. Sortie du script [`demo.sh`](../visibilite/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. crates, tests et fonctionnalités
-- rustc --extern noyau=libnoyau.rlib externe/marge.rs
error[E0616]: field `prix_achat` of struct `noyau::catalogue::Produit` is private
 --> externe/marge.rs:7:29
  |
7 |     println!("{:?}", moulin.prix_achat);
  |                             ^^^^^^^^^^ private field
```

Il existe aussi `pub(super)`, visible du module parent, et
`pub(in crate::catalogue)`, visible d'un module précis. En pratique, `pub`,
`pub(crate)` et privé suffisent presque toujours.

## Réexporter : l'API n'est pas l'arbre des fichiers

`Produit` est défini dans `catalogue::produit`, mais ce chemin est un détail
d'organisation. `catalogue/mod.rs` le **réexporte** :

```rust
mod produit;

pub use produit::Produit;
```

Le module `produit` reste privé ; l'utilisateur écrit
`noyau::catalogue::Produit`. On peut déplacer le fichier sans casser
personne. Beaucoup de crates offrent en plus un **prélude**, ce que la
plupart des utilisateurs importent d'un coup :

```rust
pub mod prelude {
    pub use crate::catalogue::{Centimes, Produit};
    pub use crate::panier::Panier;
}
```

La caisse commence par `use noyau::prelude::*;`.

## Les tests : à côté du code, et dans la documentation

Un module de tests, compilé seulement par `cargo test`, se place à la fin
du fichier qu'il teste. Comme il est un sous-module, il voit les éléments
privés de son parent : on teste `tarifs`, privé, sans l'ouvrir
([`src/tarifs.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/boutique-noyau/src/tarifs.rs)) :

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pas_de_remise_sous_dix_articles() {
        assert_eq!(remise_quantite(10_000, 9), 0);
        assert_eq!(remise_quantite(10_000, 10), 500);
    }
}
```

Les exemples écrits dans la documentation (`///` ou `//!`, entre ```` ``` ````)
sont **compilés et exécutés** par `cargo test`, comme des tests. Un exemple
de documentation périmé fait échouer la construction :

```text
-- cargo test -p boutique-noyau
running 1 test
test tarifs::tests::pas_de_remise_sous_dix_articles ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
   Doc-tests noyau
running 2 tests
test boutique-noyau/src/catalogue/produit.rs - catalogue::produit::Produit::new (line 19) ... ok
test boutique-noyau/src/lib.rs - (line 3) ... ok
```

Les tests de documentation s'exécutent depuis l'extérieur de la crate : ils
vérifient aussi que l'exemple n'utilise que l'API publique. Les tests
d'intégration, dans un dossier `tests/`, sont dans le même cas.

## Les fonctionnalités optionnelles

Une **fonctionnalité** (*feature*) est un drapeau de compilation, déclaré
dans `Cargo.toml` :

```toml
[features]
default = []
# Les promotions saisonnières : du code compilé seulement si on le demande.
promotions = []
```

Le module `promotions` n'est compilé que si elle est demandée
(`#[cfg(feature = "promotions")]`), par `--features promotions`, ou par la
crate qui dépend de `boutique-noyau` (`features = ["promotions"]`).

```text
-- cargo run --release --features promotions --bin caisse
-- soldes : le moulin à 26,32 €
```

Sans la fonctionnalité, le code n'est pas dans le binaire, et ses
dépendances ne sont pas téléchargées. Tokio, au chapitre II.14, en offre
des dizaines : on n'a compilé que le temps, les macros et l'exécuteur. Une
règle à respecter : les fonctionnalités **ajoutent**, elles ne retirent pas,
car Cargo active l'union de celles que demandent toutes les crates d'un
programme.
