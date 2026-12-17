---
title: "II.4.2 La règle des emprunts"
weight: 2
---

# II.4.2 La règle des emprunts

## Plusieurs lecteurs ou un seul écrivain

À tout moment, une valeur peut avoir :

- **autant d'emprunts partagés** `&T` que l'on veut, et alors personne ne la
  modifie ;
- **ou un seul emprunt exclusif** `&mut T`, et alors personne d'autre ne la
  lit ni ne la modifie.

Le propriétaire lui-même est soumis à la règle : tant que sa valeur est
prêtée en lecture, il ne peut pas la modifier.

## E0502 : modifier ce que l'on parcourt

La boutique offre un filtre par paquet de café. Première idée : parcourir le
panier, et ajouter un filtre à chaque paquet trouvé
([`refus/iteration.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/emprunts/refus/iteration.rs)).
Sortie du script [`demo.sh`](../references/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- rustc --edition 2024 refus/iteration.rs
error[E0502]: cannot borrow `lignes` as mutable because it is also borrowed as immutable
  --> refus/iteration.rs:13:13
   |
10 |       for ligne in &lignes {
   |       -            -------
   |       |            |
   |       |            immutable borrow occurs here
   |  _____|            immutable borrow later used here
…
   = help: consider using an index-based loop instead, or collecting modifications into a separate collection
```

La boucle emprunte `lignes` en lecture ; `push` voudrait l'emprunter en
écriture pendant ce temps. Ce n'est pas une prudence excessive : c'est
exactement le bug du [chapitre I.1](../../../decouvrir/introduction/memoire/).
`push` peut réallouer le tampon du vecteur, et la boucle continuerait de lire
l'ancien, déjà libéré. En C++, le même code compile, et lit de la mémoire
libérée dès que `push` réalloue.

La correction suit le conseil du compilateur : calculer d'abord les lignes
offertes, en lisant, puis les ajouter, en écrivant
([`src/bin/offerts.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/emprunts/src/bin/offerts.rs)) :

```rust
let offerts: Vec<Ligne> = lignes
    .iter()
    .filter(|l| l.produit == "Café en grains")
    .map(|l| Ligne {
        produit: "Filtre offert".to_string(),
        quantite: l.quantite,
        centimes: 0,
    })
    .collect(); // fin de l'emprunt partagé
lignes.extend(offerts); // emprunt exclusif
```

```text
-- cargo run --bin offerts
   3 × Café en grains
   1 × Moulin
   3 × Filtre offert
```

## E0499 : deux écrivains

Deux emprunts exclusifs en même temps sont refusés de la même façon
([`refus/deux_ecrivains.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/emprunts/refus/deux_ecrivains.rs)) :

```text
-- rustc --edition 2024 refus/deux_ecrivains.rs
error[E0499]: cannot borrow `panier` as mutable more than once at a time
 --> refus/deux_ecrivains.rs:5:21
  |
4 |     let client = &mut panier;
  |                  ----------- first mutable borrow occurs here
5 |     let promotion = &mut panier;
  |                     ^^^^^^^^^^^ second mutable borrow occurs here
6 |     client.push("Moulin".to_string());
  |     ------ first borrow later used here
```

Avec un seul écrivain à la fois, une fonction qui reçoit un `&mut Panier`
sait que personne ne modifiera le panier dans son dos pendant qu'elle
travaille. Le compilateur s'en sert aussi : il peut garder une valeur dans un
registre sans craindre qu'un autre pointeur ne la change.

## Un emprunt finit à sa dernière utilisation

Un emprunt ne dure pas jusqu'à la fin du bloc, mais jusqu'à sa **dernière
utilisation**. Ce programme est accepté
([`src/bin/fin_emprunt.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/emprunts/src/bin/fin_emprunt.rs)) :

```rust
let mut lignes = vec!["Moulin".to_string()];
let premiere = &lignes[0];
println!("première ligne : {premiere}");
lignes.push("Filtre".to_string());
println!("{} lignes", lignes.len());
```

```text
-- cargo run --bin fin_emprunt
première ligne : Moulin
2 lignes
```

`premiere` n'est plus utilisée après le premier `println!` : l'emprunt
partagé est fini quand `push` demande l'emprunt exclusif. Les messages
d'erreur le montrent d'ailleurs : ils désignent toujours la ligne où le
premier emprunt est « *later used here* », utilisé plus tard. Déplacer le
`println!` de `premiere` après le `push` ferait refuser le programme.

> [!TIP]
> Face à E0502 ou E0499, la question à se poser : « est-ce que j'ai besoin
> de lire et d'écrire **en même temps** ? ». Souvent non : on peut finir la
> lecture, garder ce qu'il faut dans une variable, puis écrire. C'est ce que
> fait la correction des filtres offerts.
