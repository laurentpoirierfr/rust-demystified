---
title: "I.1.2 Le compilateur comme relecteur"
weight: 2
---

# I.1.2 Le compilateur comme relecteur

## Le même panier, en Rust

Le programme de la [page précédente](../memoire/), traduit ligne pour ligne
([`refus/panier.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/introduction/refus/panier.rs)) :

```rust
let mut panier = Vec::with_capacity(1);
panier.push(Ligne { produit: "Moulin à café".into(), quantite: 1 });
let premiere = &mut panier[0];
panier.push(Ligne { produit: "Filtre".into(), quantite: 2 });
premiere.quantite = 3;
```

Le script [`demo.sh`](demo.sh) le compile. Sortie complète :
[`resultats.txt`](resultats.txt).

```text
== rustc --edition 2024 refus/panier.rs
error[E0499]: cannot borrow `panier` as mutable more than once at a time
  --> refus/panier.rs:13:5
   |
12 |     let premiere = &mut panier[0];
   |                         ------ first mutable borrow occurs here
13 |     panier.push(Ligne { produit: "Filtre".into(), quantite: 2 });
   |     ^^^^^^ second mutable borrow occurs here
14 |     premiere.quantite = 3;
   |     --------------------- first borrow later used here
```

Le message se lit comme une relecture de code, en trois temps :

1. **ligne 12** : `premiere` emprunte le panier, en écriture (`&mut`) ;
2. **ligne 13** : `push` a besoin, lui aussi, d'emprunter le panier en
   écriture, puisqu'il peut le réallouer ;
3. **ligne 14** : le premier emprunt sert encore après le second. C'est là le
   défaut : les deux emprunts se chevauchent.

Le compilateur n'a pas cherché un risque de réallocation. Il a appliqué une
règle générale, qui couvre ce cas et beaucoup d'autres.

## La règle des emprunts

En Rust, chaque valeur a **un propriétaire**, une seule variable, qui la
libère en sortant de sa portée. Les autres y accèdent par des **emprunts**
(*borrows*), et le vérificateur d'emprunts (*borrow checker*) impose, à chaque
instant :

> **soit** autant de références partagées (`&T`) qu'on veut, en lecture
> seule ;
> **soit** une seule référence exclusive (`&mut T`), en lecture et en écriture.

Jamais les deux à la fois. Plusieurs lecteurs, ou un seul écrivain. Une
référence ne peut pas non plus survivre à la valeur qu'elle désigne. La
possession, les emprunts et les durées de vie ont chacun leur chapitre
(II.3 à II.5). Ici, il suffit de voir ce que la règle interdit.

La correction consiste à ne plus garder la référence pendant l'ajout : on la
prend après ([`src/bin/panier.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/introduction/src/bin/panier.rs)).

```rust
panier.push(Ligne { produit: "Filtre".into(), quantite: 2 });
let premiere = &mut panier[0]; // emprunt pris après l'ajout
premiere.quantite = 3;
```

```text
== cargo run --bin panier (version corrigée)
Moulin à café : 3
(code de sortie : 0)
```

> [!TIP]
> `rustc --explain E0499` affiche une explication de l'erreur, avec un exemple
> et sa correction. Chaque code d'erreur a la sienne.

## Le dernier moulin

La même règle protège la concurrence. Deux clients, Alice et Bruno, achètent
en même temps le dernier moulin en stock. Chacun est servi par un fil
d'exécution qui décrémente le stock
([`refus/stock.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/introduction/refus/stock.rs)) :

```rust
let mut stock: u32 = 1;
thread::scope(|s| {
    s.spawn(|| stock -= 1);
    s.spawn(|| stock -= 1);
});
```

En C++ ou en Go, ce programme compile : c'est une course aux données. Le
détecteur de Go (`go run -race`) la signale s'il la voit passer pendant
l'exécution. Rust la refuse à la compilation, avec la même erreur :

```text
error[E0499]: cannot borrow `stock` as mutable more than once at a time
  --> refus/stock.rs:10:17
```

Chaque fil veut un emprunt exclusif du stock, et les deux vivent en même temps.
Pour partager une donnée modifiable entre fils, il faut un type qui sérialise
les accès, comme `Mutex`
([`src/bin/stock.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/introduction/src/bin/stock.rs)) :

```rust
let mut restant = stock.lock().unwrap();
if *restant > 0 {
    *restant -= 1;
    ventes.lock().unwrap().push(client);
}
```

```text
== cargo run --bin stock (version corrigée)
ventes : 1
stock restant : 0
(code de sortie : 0)
```

Une seule vente aboutit. Le verrou n'est pas une convention que le
programmeur doit penser à respecter : la donnée est *dans* le `Mutex`, et on
ne peut l'atteindre qu'en le verrouillant. Les traits `Send` et `Sync`, qui
disent quels types peuvent passer d'un fil à l'autre, font le reste (voir le
chapitre II.13).

## Ce que la règle coûte, et ce qu'elle ne couvre pas

Les vérifications se font **à la compilation**. Le programme produit n'a ni
ramasse-miettes, ni compteur caché, ni contrôle d'emprunt à l'exécution. La
libération est insérée par le compilateur à la fin de la portée du
propriétaire : elle est déterministe, comme un destructeur C++. Le coût est
ailleurs : un temps de compilation plus long, et une courbe d'apprentissage.
Il faut apprendre à écrire des programmes que le vérificateur accepte.

> [!WARNING]
> Rust garantit l'absence d'erreurs de mémoire et de courses aux données dans
> le code sûr. Il ne garantit pas l'absence de bugs : un interblocage
> (*deadlock*), une fuite mémoire (un cycle de `Rc`, par exemple), une panique
> sur un index hors limites ou une erreur de logique restent possibles. Et le
> mot-clé `unsafe` permet de lever certaines vérifications. Le code qui l'emploie
> doit alors tenir lui-même les promesses du compilateur (chapitre II.17).

La [page suivante](../versions/) montre comment un langage aussi strict évolue
sans casser les programmes déjà écrits.
