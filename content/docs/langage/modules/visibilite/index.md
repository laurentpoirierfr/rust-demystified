---
title: "II.15.1 Modules et visibilité"
weight: 1
---

# II.15.1 Modules et visibilité

## Un module par fichier

Un module se déclare par `mod nom;` dans son parent, et son contenu est dans
`nom.rs`, ou dans `nom/mod.rs` s'il a lui-même des sous-modules. Rien n'est
découvert automatiquement : un fichier non déclaré n'est pas compilé. Sortie
du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. modules et visibilité
-- arbre des sources
   src/bin/caisse.rs
   src/catalogue/mod.rs
   src/catalogue/produit.rs
   src/lib.rs
   src/panier.rs
   src/promotions.rs
   src/tarifs.rs
```

La racine de la bibliothèque, `src/lib.rs`, déclare les modules
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/boutique-noyau/src/lib.rs)) :

```rust
pub mod catalogue;
pub mod panier;

mod tarifs; // privé : un détail d'implémentation

#[cfg(feature = "promotions")]
pub mod promotions;
```

`src/bin/caisse.rs` est un exécutable du même paquet. Il utilise la
bibliothèque comme le ferait n'importe quelle autre crate, par son nom,
`noyau`, et ne voit que ce qui est public.

## Privé par défaut

Tout élément (fonction, type, champ, module) est **privé** à son module et
à ses descendants. `pub` le rend visible au parent, et donc, de proche en
proche, à qui peut atteindre le parent.

Le produit garde son prix privé, pour que personne ne le mette à zéro
([`src/catalogue/produit.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/boutique-noyau/src/catalogue/produit.rs)) :

```rust
pub struct Produit {
    pub reference: String,
    pub nom: String,
    prix: Centimes,
    /// Visible dans toute la crate, pas au-dehors.
    pub(crate) prix_achat: Centimes,
}
```

On le lit par `prix()`, on le change par `changer_prix`, qui refuse un prix
nul :

```text
-- cargo run --release --bin caisse
-- Moulin à 34,90 €
   Err("REF-1 : un prix nul est refusé")
-- 10 articles : total 32,97 €, marge 10,95 €
-- fonctionnalité promotions absente
```

Écrire le champ directement est refusé :

```text
-- rustc --edition 2024 refus/champ_prive.rs
error[E0616]: field `prix` of struct `Produit` is private
  --> refus/champ_prive.rs:17:12
   |
17 |     moulin.prix = 0;
   |            ^^^^ private field
```

Un seul champ privé suffit à interdire la construction littérale
`Produit { … }` hors du module : tout produit passe par `new`, qui garantit
les invariants. C'est l'encapsulation de Java, appliquée par défaut.

## Un module privé

Les règles de remise (5 % à partir de 10 articles) sont dans `tarifs`, un
module privé : le panier s'en sert, personne d'autre ne peut l'appeler.

```text
-- rustc --edition 2024 refus/module_prive.rs
error[E0603]: module `tarifs` is private
  --> refus/module_prive.rs:11:30
   |
11 |     println!("{}", boutique::tarifs::remise_quantite(10_000));
   |                              ^^^^^^  --------------- function `remise_quantite` is not publicly re-exported
   |                              |
   |                              private module
```

La fonction est `pub(crate)`, mais le module qui la contient ne l'est pas :
la visibilité d'un élément est limitée par celle de tous ses parents.

## Les chemins

Un chemin désigne un élément depuis la racine de la crate (`crate::`), le
module parent (`super::`), ou le module courant (`self::`). `use` crée un
raccourci
([`src/panier.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/boutique-noyau/src/panier.rs)) :

```rust
use crate::catalogue::{Centimes, Produit};
use crate::tarifs;
```

Puis `tarifs::remise_quantite(brut, articles)`. L'usage est d'importer les
types par leur nom, et les fonctions par leur module : à la lecture,
`tarifs::remise_quantite` dit d'où elle vient.
