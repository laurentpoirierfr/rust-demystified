---
title: "II.10.1 Les fermetures"
weight: 1
---

# II.10.1 Les fermetures

## Trois façons de capturer

Une fermeture s'écrit `|paramètres| corps`, et peut utiliser les variables
visibles là où elle est écrite. Selon ce qu'elle en fait, elle implémente un
ou plusieurs des trois traits `Fn`
([`src/bin/fermetures.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/iterateurs/src/bin/fermetures.rs)) :

```rust
    // Fn : lit son environnement.
    let seuil = 1000;
    let cher = |p: &u32| *p > seuil;
    println!(
        "-- Fn : {} produits à plus de 10 €",
        prix.iter().filter(|p| cher(p)).count()
    );

    // FnMut : modifie son environnement.
    let mut total = 0;
    pour_chaque(&prix, |p| total += p);
    println!("-- FnMut : total {total} centimes");

    // FnOnce : consomme ce qu'elle capture.
    let commande = vec!["Moulin".to_string(), "Filtre".to_string()];
    let expedier = move || commande; // rend le vecteur capturé : appelable une fois
    let expedie = expedier();
    println!("-- FnOnce : {expedie:?} expédiés");
```

| Trait | La fermeture… | Capture | Appelable |
|---|---|---|---|
| `Fn` | lit ce qu'elle capture | par `&` | autant de fois que voulu, même en parallèle |
| `FnMut` | modifie ce qu'elle capture | par `&mut` | plusieurs fois, une à la fois |
| `FnOnce` | consomme ce qu'elle capture | par valeur | une seule fois |

Ce sont les règles d'emprunt du [chapitre II.4](../../emprunts/) appliquées
aux fermetures : `cher` emprunte `seuil` en lecture, la fermeture passée à
`pour_chaque` emprunte `total` en écriture, le temps de l'appel. Une fonction
qui accepte une fermeture dit ce qu'elle va en faire :

```rust
fn pour_chaque<F: FnMut(u32)>(prix: &[u32], mut operation: F) {
    for &p in prix {
        operation(p);
    }
}
```

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. les fermetures
-- cargo run --release --bin fermetures
-- Fn : 2 produits à plus de 10 €
-- FnMut : total 6750 centimes
-- FnOnce : ["Moulin", "Filtre"] expédiés
```

Passer une fermeture qui ne peut être appelée qu'une fois là où on en attend
une qui peut l'être plusieurs fois est refusé :

```text
-- rustc --edition 2024 refus/fn_once.rs
error[E0507]: cannot move out of `commande`, a captured variable in an `Fn` closure
  --> refus/fn_once.rs:10:31
   |
 9 |     let commande = vec!["Moulin".to_string()];
   |         -------- captured outer variable
10 |     appeler_deux_fois(move || commande);
   |                       ------- ^^^^^^^^ move occurs because `commande` has type `Vec<String>`, which does not implement the `Copy` trait
   |                       |
   |                       captured by this `Fn` closure
   |
help: `Fn` and `FnMut` closures require captured values to be able to be consumed multiple times, but `FnOnce` closures may consume them only once
```

Au second appel, le vecteur aurait déjà été rendu au premier.

## `move` et les fermetures qui survivent

Par défaut, une fermeture emprunte. Une fermeture qui doit vivre plus
longtemps que les variables qu'elle utilise (rendue par une fonction,
envoyée à un autre thread au chapitre II.13) les **emporte** avec `move` :

```rust
fn remise(taux: u32) -> impl Fn(u32) -> u32 {
    move |centimes| centimes - centimes * taux / 100
}
```

`impl Fn(u32) -> u32` dit « un type qui implémente ce trait », sans le
nommer : chaque fermeture a son propre type, anonyme, généré par le
compilateur. Ce type est une structure qui contient exactement ce qui est
capturé :

```text
-- remise(20)(3490) = 2792, remise(10)(3490) = 3141
-- tailles : fermeture sans capture 0 octets, remise(20) 4 octets
```

La fermeture de `remise` pèse 4 octets : le `u32` du taux, rien d'autre.
Pas d'allocation, pas de pointeur vers un environnement. Comme le type est
connu à la compilation, l'appel peut être intégré dans l'appelant, comme une
fonction générique (chapitre II.9). En Java ou en Go, une fermeture qui
capture est un objet alloué sur le tas, appelé par un pointeur.
