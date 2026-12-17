---
title: "I.6.2 La qualité du code"
weight: 2
---

# I.6.2 La qualité du code

## Un brouillon qui compile

Un collègue ajoute à `noyau` une fonction qui rend le montant de la plus
grosse ligne d'une commande
([`etapes/brouillon.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/outils-cargo/etapes/brouillon.rs)) :

```rust
/// Le montant de la plus grosse ligne d'une commande (voir aussi [`Rapport::totale`]).
pub fn plus_grosse_ligne(commande: &Vec<Ligne>) -> Option<Decimal> {
    if commande.len() == 0 { return None; }
    let mut max = commande[0].montant().clone();
    for i in 1..commande.len() {
        if commande[i].montant() > max { max = commande[i].montant(); }
    }
    return Some(max);
}
```

Elle compile, et elle donne le bon résultat. Trois outils livrés avec Rust la
relisent : `rustfmt` pour la forme, `clippy` pour les maladresses, `rustdoc`
pour la documentation. Le script [`demo.sh`](../construire/demo.sh) les
lance tour à tour. Sortie : [`resultats.txt`](resultats.txt).

## `cargo fmt` : une seule mise en forme

```text
== 4. le brouillon : cargo fmt --check
(il compile)
Diff in ~/projets/outils-cargo/noyau/src/lib.rs:169:
 
 /// Le montant de la plus grosse ligne d'une commande (voir aussi [`Rapport::totale`]).
 pub fn plus_grosse_ligne(commande: &Vec<Ligne>) -> Option<Decimal> {
-    if commande.len() == 0 { return None; }
+    if commande.len() == 0 {
+        return None;
+    }
…
(code de sortie : 1)
```

`cargo fmt` réécrit les fichiers ; `cargo fmt --check` montre seulement la
différence, et échoue s'il y en a une. Rust a une mise en forme officielle,
que presque tous les projets adoptent sans la régler : on ne discute plus de la
place des accolades en revue de code. L'intégration continue lance
`cargo fmt --check`, et l'éditeur formate à l'enregistrement.

## `cargo clippy` : plus de 700 règles

`clippy` est un compilateur qui, au lieu de produire du code, signale ce qui
pourrait être écrit plus simplement, plus vite ou plus correctement. Sur le
brouillon, il trouve cinq remarques. Les deux premières :

```text
== 5. cargo clippy
warning: unneeded `return` statement
   --> noyau/src/lib.rs:177:5
    |
177 |     return Some(max);
    |     ^^^^^^^^^^^^^^^^
…
warning: writing `&Vec` instead of `&[_]` involves a new object where a slice will do
   --> noyau/src/lib.rs:171:36
    |
171 | pub fn plus_grosse_ligne(commande: &Vec<Ligne>) -> Option<Decimal> {
    |                                    ^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#ptr_arg
    = note: `#[warn(clippy::ptr_arg)]` on by default
help: change this to
    |
171 - pub fn plus_grosse_ligne(commande: &Vec<Ligne>) -> Option<Decimal> {
171 + pub fn plus_grosse_ligne(commande: &[Ligne]) -> Option<Decimal> {
    |
```

| Règle | Ce qu'elle dit |
|---|---|
| `needless_return` | la dernière expression d'un bloc est sa valeur : `return` est inutile |
| `ptr_arg` | `&Vec<Ligne>` n'accepte qu'un `Vec` ; `&[Ligne]` accepte aussi un tableau ou une partie de vecteur |
| `len_zero` | `commande.is_empty()` dit l'intention mieux que `len() == 0` |
| `clone_on_copy` | `Decimal` se copie ; `.clone()` est du bruit |
| `needless_range_loop` | la boucle sur les indices cache un parcours : un itérateur suffit |

Chaque remarque donne son nom, un lien vers son explication et, souvent, la
correction. `cargo clippy --fix` applique celles qui sont sûres. Les règles
se règlent par projet, dans une table `[lints]` du `Cargo.toml`, et
l'intégration continue lance `cargo clippy -- -D warnings`, qui transforme
les avertissements en erreurs.

## `cargo doc` : la documentation vérifiée

`cargo doc` produit le site de documentation du projet, à partir des
commentaires `///`, au même format que celui de la bibliothèque standard
et de [docs.rs](https://docs.rs). Il vérifie aussi les liens entre éléments,
écrits entre crochets :

```text
== 6. cargo doc, puis le brouillon corrigé
warning: unresolved link to `Rapport::totale`
   --> noyau/src/lib.rs:170:69
    |
170 | /// Le montant de la plus grosse ligne d'une commande (voir aussi [`Rapport::totale`]).
    |                                                                     ^^^^^^^^^^^^^^^ the struct `Rapport` has no field or associated item named `totale`
…
   Generated ~/projets/outils-cargo/target/doc/noyau/index.html and 1 other file
```

La méthode s'appelle `total`, pas `totale`. Un lien mort dans la
documentation est signalé comme une erreur de compilation le serait. Et les
exemples de la documentation sont des tests (voir le
[chapitre I.5](../../premier-programme/test/)) : la documentation ne peut pas
dériver du code sans que `cargo test` le voie.

## Le brouillon corrigé

Toutes les remarques appliquées, la fonction tient en une ligne
([`etapes/corrige.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/outils-cargo/etapes/corrige.rs)) :

```rust
/// Le montant de la plus grosse ligne d'une commande (voir aussi [`Rapport::total`]).
///
/// ```
/// use noyau::{Ligne, CATALOGUE, plus_grosse_ligne};
///
/// assert_eq!(plus_grosse_ligne(&[]), None);
/// let commande = [
///     Ligne { produit: &CATALOGUE[4], quantite: 3 },
///     Ligne { produit: &CATALOGUE[0], quantite: 1 },
/// ];
/// assert_eq!(plus_grosse_ligne(&commande).unwrap().to_string(), "10.10");
/// ```
pub fn plus_grosse_ligne(commande: &[Ligne]) -> Option<Decimal> {
    commande.iter().map(Ligne::montant).max()
}
```

`max()` rend déjà `None` sur une commande vide : le cas particulier disparaît.

```text
-- corrigé : cargo fmt --check, cargo clippy -- -D warnings, cargo doc, cargo test --doc
   fmt : rien à reformater
   clippy : aucun avertissement
   doc : aucun avertissement
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

> [!TIP]
> Les quatre commandes de ce bloc font une bonne intégration continue de
> départ : `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`
> et `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`. Elles ne demandent
> rien d'autre que Rust.
