---
title: "IV.2.2 Les durées de vie non lexicales"
weight: 2
---

# IV.2.2 Les durées de vie non lexicales

## Un emprunt qui dure jusqu'à l'accolade

Jusqu'en 2018, un emprunt durait jusqu'à la fin du **bloc** où vivait la
référence, même si elle ne servait plus : sa durée de vie était
**lexicale**. Le programme suivant emprunte le stock pour décrémenter les
moulins, puis, l'emprunt terminé en pratique, relit et modifie le stock
([`temoins/emprunt.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/emprunt.rs)) :

```rust
    let moulins = stock.get_mut("CAF-0042").unwrap();
    *moulins -= 1;
    // L'emprunt mutable `moulins` n'est plus utilisé : on peut relire.
    stock.insert("FIL-0007", 500);
    println!("{} références", stock.len());
```

Sortie du script [`demo.sh`](../modules/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. les durées de vie non lexicales
-- rustc +1.30.0 --edition 2015 temoins/emprunt.rs
error[E0499]: cannot borrow `stock` as mutable more than once at a time
  --> temoins/emprunt.rs:12:5
   |
9  |     let moulins = stock.get_mut("CAF-0042").unwrap();
   |                   ----- first mutable borrow occurs here
...
12 |     stock.insert("FIL-0007", 500);
   |     ^^^^^ second mutable borrow occurs here
...
24 | }
   | - first borrow ends here
…
error: aborting due to 4 previous errors
```

« first borrow ends here », sur l'accolade de la ligne 24 : pour Rust 1.30,
`moulins` emprunte le stock jusqu'à la fin de `main`. Quatre erreurs, et la
seule correction possible était d'ajouter des blocs `{ … }` artificiels
autour de chaque emprunt. C'était la principale raison pour laquelle on
disait le vérificateur d'emprunts « contre » le programmeur.

## Rust 1.31 : selon l'édition

Les **durées de vie non lexicales** (NLL) calculent la durée d'un emprunt à
partir du graphe de contrôle du programme : un emprunt finit à sa
**dernière utilisation**. Elles sont arrivées avec Rust 1.31, pour la seule
édition 2018 :

```text
-- rustc +1.30.0 --edition 2018 temoins/emprunt.rs
error: Edition 2018 is unstable and only available for nightly builds of rustc.
…
-- rustc +1.31.0 --edition 2015 temoins/emprunt.rs
error[E0499]: cannot borrow `stock` as mutable more than once at a time
…
-- rustc +1.31.0 --edition 2018 temoins/emprunt.rs
-- ./prog
2 références
thé : 0
```

Même compilateur, même fichier : quatre erreurs en 2015, aucune en 2018.
L'édition 2018 n'existait pas sur le canal stable de Rust 1.30 : elle est
arrivée avec 1.31, comme une fonctionnalité qui prend le train (IV.1.2).

## Puis pour tout le monde

NLL ne cassait pas de code : elles acceptent plus de programmes, et n'en
refusent aucun de plus, à quelques défauts de sûreté près de l'ancien
vérificateur. Elles ont donc été étendues à l'édition 2015 : d'abord en
avertissant pour ces défauts (Rust 1.36), puis complètement.

```text
-- rustc +stable --edition 2015 temoins/emprunt.rs
-- ./prog
2 références
thé : 0
```

C'est le cas le plus fréquent : une édition sert de **point d'entrée** à une
nouveauté, qui rejoint ensuite les autres éditions si elle ne casse rien.
Seul ce qui casse réellement du code (un mot réservé, une règle de chemin)
reste propre à une édition.

Le cas encore refusé aujourd'hui, rendre une référence empruntée sous
condition puis emprunter à nouveau dans l'autre branche (« problem case
#3 »), attend le vérificateur suivant, **Polonius**, en développement sur
nightly.
