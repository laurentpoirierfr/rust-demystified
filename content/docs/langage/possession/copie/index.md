---
title: "II.3.2 Copy et Clone"
weight: 2
---

# II.3.2 `Copy` et `Clone`

## `Copy` : ce qui se copie seul

Un entier ne se déplace pas : il se **copie**, et l'original reste
utilisable. Sortie du script [`demo.sh`](../proprietaire/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. Copy et Clone
-- cargo run --release --bin copie
-- Copy : stock = 3, copie = 3
```

Un type est **`Copy`** quand le copier octet par octet suffit à en faire une
valeur indépendante : il ne possède rien d'autre que ses propres octets.
C'est le cas :

- des entiers, flottants, booléens et `char` ;
- des références partagées `&T` (chapitre II.4) ;
- des tuples et tableaux de types `Copy` ;
- des structures et énumérations qui le déclarent, si tous leurs champs le
  sont : `#[derive(Clone, Copy)]`.

Un type qui possède une ressource, comme un tampon sur le tas, ne peut pas
être `Copy` : deux copies octet par octet posséderaient le même tampon. Le
compilateur le refuse dès la déclaration
([`refus/copy_string.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/possession/refus/copy_string.rs)) :

```text
-- rustc --edition 2024 refus/copy_string.rs
error[E0204]: the trait `Copy` cannot be implemented for this type
 --> refus/copy_string.rs:4:8
  |
3 | #[derive(Clone, Copy)]
  |                 ---- in this derive macro expansion
4 | struct Ligne {
  |        ^^^^^
5 |     produit: String,
  |     --------------- this field does not implement `Copy`
```

Pour la même raison, un type `Copy` ne peut pas avoir de `Drop` (voir la
[page suivante](../liberation/)) : s'il avait quelque chose à libérer, il ne
pourrait pas être copié sans précaution.

## `Clone` : dupliquer, explicitement

`Clone` duplique une valeur **en profondeur** : un nouveau tampon sur le tas,
de nouvelles chaînes pour chaque ligne. L'appel est toujours explicite,
`.clone()` : une copie coûteuse se voit dans le code.

```rust
let double = panier.clone();
```

```text
-- Clone : même tampon sur le tas : false, totaux 3490 et 3490
```

Deux tampons distincts, deux paniers indépendants : modifier l'un ne change
pas l'autre.

## Le coût, mesuré

Le programme
[`src/bin/copie.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/possession/src/bin/copie.rs)
remplit un panier de 100 000 lignes, chacune avec son nom de produit, puis
le déplace et le clone, sept fois, et garde le meilleur temps :

```text
-- 100 000 lignes, meilleur de 7 passages
   déplacer :     0.018 µs
   cloner   :  3377.560 µs
```

Sur trois exécutions du script, le clonage a pris de 3,31 à 3,38 ms, et le
déplacement de 16 à 18 ns.

- **Déplacer** copie 24 octets. Les 18 ns mesurées sont, pour l'essentiel,
  le coût des deux lectures d'horloge : le déplacement lui-même est en
  dessous de ce que la mesure sait voir.
- **Cloner** alloue un tampon pour 100 000 lignes, puis 100 000 chaînes, une
  par nom de produit : environ 34 ns par ligne.

Le rapport est de plus de cent mille contre un. Et il grandit avec le panier :
le déplacement coûte toujours 24 octets, le clonage grandit avec la taille
des données.

> [!TIP]
> Un `.clone()` pour faire taire le compilateur est souvent le signe qu'un
> emprunt suffisait. Sur une petite valeur, il ne coûte presque rien ; dans
> une boucle, ou sur une grosse structure, il se voit. Clippy signale
> certains clones inutiles, comme `clone_on_copy` au
> [chapitre I.6](../../../decouvrir/outils-cargo/qualite/).

## Résumé

| | Déplacement | `Copy` | `Clone` |
|---|---|---|---|
| écrit | `let b = a;` | `let b = a;` | `let b = a.clone();` |
| ce qui est copié | la partie sur la pile | la partie sur la pile, qui est tout | tout, en profondeur |
| `a` après | inutilisable | utilisable | utilisable |
| coût | constant, quelques octets | constant, quelques octets | proportionnel à la taille |
