---
title: "V.15.1 Un module WebAssembly"
weight: 1
---

# V.15.1 Un module WebAssembly

## Une machine virtuelle portable

**WebAssembly** (Wasm) est un format d'instructions pour une machine
virtuelle simple : des entiers, des flottants, une mémoire linéaire, des
fonctions. Tous les navigateurs l'exécutent, et des moteurs autonomes
(wasmtime, wasmer) aussi, sur le serveur. Un module ne peut **rien** faire
d'autre que calculer : pas de fichiers, pas de réseau, pas d'horloge, sauf
ce que l'hôte lui fournit explicitement. Rust le vise comme une cible de
plus : `wasm32-unknown-unknown`.

## La règle, en module autonome

La règle de promotion est une fonction ordinaire
([`wasm/promotions/src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/wasm/promotions/src/lib.rs)) :

```rust
pub fn remise(prix_centimes: u64, quantite: u32) -> u64 {
    let total = prix_centimes * quantite as u64;
    match quantite {
        0..10 => 0,
        10..50 => total / 10,
        _ => total * 15 / 100,
    }
}
```

Pour le module autonome, la crate se passe de la bibliothèque standard
(`no_std`), fournit un allocateur minimal et un gestionnaire de
panique, et exporte des fonctions au format C, qui ne prennent et ne
rendent que des nombres :

```rust
    pub extern "C" fn remise_volume(prix_centimes: u64, quantite: u32) -> u64 {
        remise(prix_centimes, quantite)
    }
```

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo build --target wasm32-unknown-unknown
   promotions.wasm (sans std, 4 règles)            4611 octets
   promotions_navigateur.wasm (std, chaînes)       43783 octets
```

4,6 Ko pour quatre règles (la bonne, et trois mauvaises pour la page
suivante). Le même code reste une crate Rust ordinaire : le serveur
l'utilise en natif, et ses tests tournent sur le PC.

## Pour le navigateur : wasm-bindgen

Une fonction Wasm ne connaît que des nombres. Passer une chaîne, c'est
l'écrire dans la mémoire du module, et passer son adresse et sa longueur.
**wasm-bindgen** génère ce code des deux côtés : il suffit d'annoter les
fonctions ([`wasm/navigateur/src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/wasm/navigateur/src/lib.rs)) :

```rust
#[wasm_bindgen]
pub fn remise(prix_centimes: u32, quantite: u32) -> u32 {
    promotions::remise(prix_centimes as u64, quantite) as u32
}
```

```text
-- wasm-bindgen --target web : wasm-bindgen 0.2.130
   promotions_navigateur_bg.wasm : 24977 octets
   promotions_navigateur.js : 7606 octets
   promotions_navigateur.d.ts : 1999 octets
-- promotions_navigateur.d.ts, les fonctions
   export function messagePanier(prix_centimes: number, quantite: number): string;
   export function referenceValide(reference: string): boolean;
   export function remise(prix_centimes: number, quantite: number): number;
```

L'outil produit le module allégé (25 Ko), un fichier JavaScript qui le
charge et convertit les chaînes, et les **types TypeScript**, commentaires
compris : le développeur du panier appelle `messagePanier(3490, 7)` comme
une fonction JavaScript, avec la complétion de son éditeur. Le navigateur
calcule la remise à chaque changement de quantité, sans requête au
serveur, avec le code exact que le serveur appliquera à la commande.
La démonstration ne lance pas de navigateur : elle s'arrête au code
généré.

## Quand choisir WebAssembly dans le navigateur

Pour un calcul partagé avec le serveur (règles de prix, validation), un
traitement lourd (image, compression, PDF), ou du code existant en Rust.
Pas pour manipuler la page : chaque accès au DOM traverse la frontière
entre Wasm et JavaScript, et coûte. Des frameworks (Leptos, Dioxus) font
des interfaces entières en Rust, mais c'est un choix d'équipe plus qu'un
gain de performance.
