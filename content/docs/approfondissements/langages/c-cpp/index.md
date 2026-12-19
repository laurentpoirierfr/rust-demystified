---
title: "V.18.2 C et C++"
weight: 2
---

# V.18.2 C et C++

## L'interface C, langue commune

Presque tous les langages savent appeler une fonction C : C++, Go, C#,
Java (par JNI ou FFM), Swift, Ruby. Exposer une **interface C**, c'est
donc exposer Rust à tous. La crate est compilée en bibliothèque statique
(`staticlib`) et dynamique (`cdylib`), et chaque fonction exportée
n'échange que des types C ([`boutique-c/src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/langages/boutique-c/src/lib.rs)) :

```rust
pub extern "C" fn boutique_panier_nouveau() -> *mut BoutiquePanier {
    Box::into_raw(Box::new(BoutiquePanier(Panier::default())))
}
```

```rust
pub unsafe extern "C" fn boutique_panier_liberer(panier: *mut BoutiquePanier) {
    if !panier.is_null() {
        drop(unsafe { Box::from_raw(panier) });
    }
}
```

Le panier reste un type Rust : C n'en voit qu'un **pointeur opaque**, et
ne peut que le passer aux fonctions de la bibliothèque. L'en-tête C n'est
pas écrit à la main : **cbindgen** le régénère à chaque compilation depuis
le code Rust (`build.rs`), avec les commentaires de documentation
([`include/boutique.h`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/langages/boutique-c/include/boutique.h)) :

```c
// Un panier, opaque pour C.
typedef struct BoutiquePanier BoutiquePanier;

// La remise, en centimes : 10 % à partir de 10 articles, 15 % à partir de 50.
uint64_t boutique_remise(uint64_t prix_centimes, uint32_t quantite);

// Crée un panier vide, à libérer par boutique_panier_liberer.
struct BoutiquePanier *boutique_panier_nouveau(void);
```

Sortie du script [`demo.sh`](../python/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo build --release -p boutique-c : en-tête et bibliothèques
   include/boutique.h : 5 fonctions, 1 type opaque
   libboutique_c.a : 23642288 octets
   libboutique_c.so : 416096 octets
-- gcc -O2 main.c libboutique_c.a
   boutique_remise(3490, 10) = 3490
   ajouter CAF-0042 : 0
   ajouter caf-42   : -1
   total : 31410 centimes
   10 millions d'appels : 1.9 ns par appel
   programme C, sans symboles : 1016952 octets
```

La bibliothèque statique pèse 23 Mo, car elle contient toute la
bibliothèque standard de Rust ; l'éditeur de liens n'en garde que ce qui
sert, et le programme C final fait 1 Mo. Un appel coûte 1,9 ns, celui d'une
fonction C ordinaire : entre C et Rust, il n'y a pas de frontière à
l'exécution. Les erreurs deviennent des codes (`-1`), comme en C.

## La propriété redevient manuelle

Rust libère le panier quand il sort de portée. C ne sait pas le faire :
c'est à lui d'appeler `boutique_panier_liberer`, une fois, et pas avant
d'avoir fini. Le programme
[`oubli.c`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/langages/boutique-c/c/oubli.c) oublie :

```text
-- gcc -fsanitize=address oubli.c : le panier n’est jamais libéré
   ==…==ERROR: LeakSanitizer: detected memory leaks
   Direct leak of 24 byte(s) in 1 object(s) allocated from:
   #1 0x… in boutique_panier_nouveau
   Indirect leak of 160 byte(s) in 1 object(s) allocated from:
   Indirect leak of 8 byte(s) in 1 object(s) allocated from:
   SUMMARY: AddressSanitizer: 192 byte(s) leaked in 3 allocation(s).
```

24 octets pour la boîte du panier (le `Vec` : pointeur, capacité,
longueur), 160 pour les lignes, 8 pour la chaîne `CAF-0042`.
AddressSanitizer le voit, mais seulement à l'exécution, et seulement si on
le lance. Les garanties de Rust s'arrêtent à la frontière : une interface
C se conçoit comme une API de C (qui possède quoi, qui libère, que vaut
`NULL`), se documente dans l'en-tête, et se teste avec les sanitizers.
Une panique qui atteindrait une fonction `extern "C"` arrête le
programme (`abort`) au lieu de traverser le code C.

## C++ avec cxx

Passer par une interface C entre Rust et C++ perd tout ce qu'ils ont en
commun : chaînes, `unique_ptr`, références, exceptions. **cxx** décrit
le pont une fois, côté Rust, et génère le code des deux côtés
([`boutique-cpp/src/main.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/langages/boutique-cpp/src/main.rs)) :

```rust
#[cxx::bridge(namespace = "fournisseur")]
mod ffi {
    unsafe extern "C++" {
        include!("boutique-cpp/cpp/tarifs.h");

        type Tarifs;
        fn nouveaux_tarifs() -> UniquePtr<Tarifs>;
        fn prix_achat(self: &Tarifs, reference: &str) -> Result<u64>;
        fn prix_lot(self: &Tarifs, reference: &str, quantite: u32) -> Result<u64>;
    }

    extern "Rust" {
        fn remise(prix_centimes: u64, quantite: u32) -> u64;
    }
}
```

La bibliothèque C++ des tarifs fournisseurs existait avant Rust
([`cpp/tarifs.cc`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/langages/boutique-cpp/cpp/tarifs.cc)). Rust l'appelle, et
elle appelle en retour la remise écrite en Rust :

```text
-- cargo run --release -p boutique-cpp : Rust et C++ avec cxx
   prix_achat(CAF-0042) = 2100
   prix_achat(XYZ-9999) : Err("tarif inconnu : XYZ-9999")
   prix_lot(CAF-0042, 10) = 37800 (C++ appelle la remise Rust)
```

L'exception `std::out_of_range` levée par le C++ arrive en Rust comme un
`Err`, parce que le pont déclare `Result<u64>`. Et le pont est vérifié
des deux côtés : déclarer `Result<u32>` pour une méthode qui rend un
`uint64_t`, c'est un refus du compilateur C++, sur le code que cxx a
généré :

```text
-- le pont déclare Result<u32> pour prix_achat, qui rend un uint64_t en C++
   error: cannot convert 'uint64_t (fournisseur::Tarifs::*)(rust::cxxbridge1::Str) const' to 'uint32_t (fournisseur::Tarifs::*)(rust::cxxbridge1::Str) const'
```

Avec une interface C écrite à la main, la même erreur aurait compilé, et
tronqué les prix en silence. Chromium et Android mélangent ainsi Rust et
C++.
