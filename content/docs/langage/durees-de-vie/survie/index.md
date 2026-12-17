---
title: "II.5.1 Une référence qui survit"
weight: 1
---

# II.5.1 Une référence qui survit

## E0597 : la commande est libérée trop tôt

Un reçu retient la première ligne d'une commande, et l'imprime plus tard. La
commande, elle, vit dans un bloc plus court
([`refus/survit.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/durees-de-vie/refus/survit.rs)) :

```rust
let premiere;
{
    let commande = Commande { lignes: vec!["Moulin".to_string()] };
    premiere = &commande.lignes[0];
} // la commande est libérée ici
println!("première ligne : {premiere}");
```

Le script [`demo.sh`](demo.sh) fait compiler ce programme. Sortie :
[`resultats.txt`](resultats.txt).

```text
== 1. une référence qui survit
-- rustc --edition 2024 refus/survit.rs
error[E0597]: `commande.lignes` does not live long enough
  --> refus/survit.rs:10:21
   |
 9 |         let commande = Commande { lignes: vec!["Moulin".to_string()] };
   |             -------- binding `commande` declared here
10 |         premiere = &commande.lignes[0];
   |                     ^^^^^^^^^^^^^^^ borrowed value does not live long enough
11 |     } // la commande est libérée ici
   |     - `commande.lignes` dropped here while still borrowed
12 |     println!("première ligne : {premiere}");
   |                                 -------- borrow later used here
```

Le message met en regard les deux durées :

- celle de la **valeur** : de la déclaration de `commande` (ligne 9) à sa
  libération, à l'accolade fermante (ligne 11) ;
- celle de l'**emprunt** : de `&commande.lignes[0]` (ligne 10) à sa dernière
  utilisation, le `println!` (ligne 12).

L'emprunt dépasse la valeur : refusé. En C, le même programme compile, et
`premiere` pointe vers une chaîne libérée ; ce qu'il affiche dépend de ce que
l'allocateur a fait de la mémoire entre-temps. C'est le **pointeur
pendant** (*dangling pointer*), l'une des familles de failles du
[chapitre I.1](../../../decouvrir/introduction/memoire/).

## E0515 : rendre une référence vers une variable locale

Une fonction qui fabrique un libellé et en rend une référence
([`refus/retour_local.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/durees-de-vie/refus/retour_local.rs)) :

```rust
fn libelle(produit: &str, quantite: u32) -> &str {
    let texte = format!("{quantite} × {produit}");
    &texte
}
```

```text
-- rustc --edition 2024 refus/retour_local.rs
error[E0515]: cannot return reference to local variable `texte`
 --> refus/retour_local.rs:4:5
  |
4 |     &texte
  |     ^^^^^^ returns a reference to data owned by the current function
```

`texte` appartient à la fonction, et il est libéré à sa sortie. Une
référence vers lui ne peut pas en sortir. La correction n'est pas une
annotation : c'est de rendre la valeur elle-même, `-> String`, et de donner
la propriété à l'appelant (chapitre II.3).

## Ce que le compilateur suit

Pour chaque référence, le compilateur calcule les points du programme où
elle est utilisée, et vérifie que la valeur empruntée vit au moins jusque-là
sans être déplacée ni modifiée à travers une autre voie. Cette analyse, le
**vérificateur d'emprunts** (*borrow checker*), travaille fonction par
fonction :

- **dans** une fonction, il voit tout le code, et calcule les durées seul ;
- **à la frontière** d'une fonction, il ne lit que la signature. Une
  fonction qui rend une référence doit donc dire, dans sa signature, à quel
  paramètre elle emprunte. C'est le rôle des annotations de la
  [page suivante](../annotations/).

Ce découpage a une conséquence pratique : modifier le corps d'une fonction ne
peut pas casser la compilation de ses appelants, tant que la signature ne
change pas.
