---
title: "II.16.1 Les macros déclaratives"
weight: 1
---

# II.16.1 Les macros déclaratives

## `catalogue!` : un tableau de produits

Écrire `Produit { reference: "REF-1", nom: "Moulin", centimes: 3490 }` pour
chaque produit de chaque test est fastidieux. Une macro déclarative accepte
une forme plus courte ([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/macros/src/lib.rs)) :

```rust
macro_rules! catalogue {
    ( $( $reference:literal => $nom:literal, $euros:literal , $cents:literal );* $(;)? ) => {
        vec![
            $( $crate::Produit {
                reference: $reference,
                nom: $nom,
                centimes: $euros * 100 + $cents,
            } ),*
        ]
    };
}
```

- Le **motif**, à gauche de `=>`, décrit ce que la macro accepte.
  `$reference:literal` capture un littéral ; les autres **fragments**
  courants sont `expr`, `ident`, `ty`, `path`, `tt` (un jeton quelconque).
- `$( … );*` est une **répétition** : zéro ou plusieurs fois, séparées par
  `;`. `$(;)?` accepte un point-virgule final facultatif.
- Le **gabarit**, à droite, reprend la répétition : un `Produit` par
  produit capturé.
- `$crate` désigne la crate qui définit la macro, quel que soit le nom sous
  lequel l'appelant l'a importée.

L'appel ressemble à un tableau, et le prix s'écrit avec une virgule, comme
sur l'étiquette :

```rust
    let produits = catalogue! {
        "REF-1" => "Moulin", 34,90;
        "REF-2" => "Filtre", 0,20;
        "REF-3" => "Théière", 24,50;
    };
```

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. les macros déclaratives
-- cargo run --release --bin vitrine
-- catalogue! : 3 produits
   REF-1 Moulin    3490 centimes
   REF-2 Filtre      20 centimes
   REF-3 Théière   2450 centimes
```

Un appel qui ne correspond à aucun motif est refusé à la compilation, avec
l'endroit où le filtrage a échoué :

```text
-- rustc --edition 2024 refus/motif.rs
error: unexpected end of macro invocation
 --> refus/motif.rs:9:59
  |
2 | macro_rules! catalogue {
  | ---------------------- when calling this macro
...
9 |     let produits = catalogue! { "REF-1" => "Moulin", 34.90 };
  |                                                           ^ missing tokens in macro arguments
  |
note: while trying to match `,`
```

`34.90` est un seul littéral flottant : la macro attendait encore une
virgule et les centimes.

## Une macro qui écrit des tests

Les cas de remise forment un tableau : un brut, un nombre d'articles, la
remise attendue. Une fonction de test par cas donne un nom à chaque échec ;
la macro les écrit :

```rust
macro_rules! cas_de_remise {
    ( $fonction:path ; $( $nom:ident : ($brut:expr, $articles:expr) => $attendu:expr ),* $(,)? ) => {
        $(
            #[test]
            fn $nom() {
                assert_eq!($fonction($brut, $articles), $attendu, "brut {} pour {} articles", $brut, $articles);
            }
        )*
    };
}
```

Dans [`tests/remises.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/macros/tests/remises.rs),
dix lignes comme `dix_articles: (10_000, 10) => 500,` deviennent dix
fonctions :

```text
-- cargo test --test remises
test arrondi_bas ... ok
test aucun_article ... ok
test cent ... ok
test cinquante ... ok
test dix_articles ... ok
test grand_panier ... ok
test neuf_articles ... ok
test onze_articles ... ok
test quarante_neuf ... ok
test un_article ... ok
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

## La récursion

Une macro peut s'appeler elle-même. `compte!` compte ses arguments : zéro
s'il n'y en a pas, sinon un plus le compte du reste.

```rust
macro_rules! compte {
    () => { 0usize };
    ($tete:tt $($reste:tt)*) => { 1usize + $crate::compte!($($reste)*) };
}
```

```text
-- compte!(a b c d) = 4
```

Le calcul est fait par le compilateur : le programme ne contient que
`1 + (1 + (1 + (1 + 0)))`, réduit à 4 par l'optimiseur.

## L'hygiène

```rust
macro_rules! plus_port {
    ($e:expr) => {{
        let total = 490;
        $e + total
    }};
}
```

L'appelant a sa propre variable `total`, qui vaut 10, et écrit
`plus_port!(total * 2)`.

```text
-- plus_port!(total * 2) = 510 : le total de l'appelant (10), pas celui de la macro
```

Avec un remplacement textuel, comme `#define` en C, `total * 2` désignerait
le `total` de la macro : 490 × 2 + 490 = 1 470. Rust garde la trace de
l'origine de chaque identifiant : le `total` écrit par l'appelant est celui
de l'appelant, celui de la macro reste à la macro. 10 × 2 + 490 = 510.
