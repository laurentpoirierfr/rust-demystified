---
title: "VI.16.1 Le catalogue en table"
weight: 1
---

# VI.16.1 Le catalogue en table

*Reprend le chapitre [II.16 Les macros](../../../../langage/macros/) · `macro_rules!`, répétition, `#[macro_export]`*

## L'énoncé

Écrire une macro `catalogue!` qui construit une `BTreeMap` des prix à partir de `"CAF-0042" => 3490, …`, accepte une virgule finale et une liste vide, et panique sur une référence en double en la citant.

## Les tests à faire passer

Ils sont dans [`src/vi16_macros/catalogue.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi16_macros/catalogue.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::boutique;

    #[test]
    fn trois_produits() {
        let c = boutique();
        assert_eq!(c.len(), 3);
        assert_eq!(c["THE-0007"], 4590);
        assert!(catalogue!().is_empty());
    }

    #[test]
    #[should_panic(expected = "référence en double : CAF-0042")]
    fn doublon_refuse() {
        let _ = catalogue! { "CAF-0042" => 1, "CAF-0042" => 2 };
    }
}
```

{{% details title="Un indice" %}}
Deux règles : `() => …` pour le cas vide, et `($($reference:literal => $prix:expr),+ $(,)?)` pour le reste. Dans l'expansion, `$( … )+` répète l'insertion une fois par paire.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::collections::BTreeMap;

/// `catalogue! { "CAF-0042" => 3490, … }` : une table des prix en centimes.
/// La virgule finale est permise, comme dans `vec!`.
#[macro_export]
macro_rules! catalogue {
    () => { ::std::collections::BTreeMap::<&'static str, u64>::new() };
    ($($reference:literal => $prix:expr),+ $(,)?) => {{
        let mut table = ::std::collections::BTreeMap::<&'static str, u64>::new();
        $(
            if table.insert($reference, $prix).is_some() {
                panic!(concat!("référence en double : ", $reference));
            }
        )+
        table
    }};
}

/// Le catalogue de la boutique.
pub fn boutique() -> BTreeMap<&'static str, u64> {
    catalogue! {
        "CAF-0042" => 3490,
        "THE-0007" => 4590,
        "BOU-0001" => 1890,
    }
}
```

Le motif `$reference:literal` n'accepte qu'un littéral, ce qui permet `concat!` dans le message de panique, construit à la compilation. Les doubles accolades font de l'expansion un bloc, donc une expression utilisable à droite d'un `let`. Les chemins complets `::std::collections::BTreeMap` rendent la macro indépendante des `use` de l'appelant. `#[macro_export]` la place à la racine de la bibliothèque, utilisable par les autres crates comme `exercices::catalogue!`. Une fonction ne pourrait pas offrir cette syntaxe ; c'est la raison d'être de la macro.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi16_macros::catalogue::
   test vi16_macros::catalogue::tests::doublon_refuse - should panic ... ok
   test vi16_macros::catalogue::tests::trois_produits ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
