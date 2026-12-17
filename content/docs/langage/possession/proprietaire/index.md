---
title: "II.3.1 Un seul propriétaire"
weight: 1
---

# II.3.1 Un seul propriétaire

## La pile et le tas

Un `Vec` ou un `String` vit en deux morceaux :

- sur la **pile**, une petite structure de taille fixe : un pointeur, une
  capacité et une longueur, soit 24 octets sur une machine 64 bits ;
- sur le **tas**, le tampon qui contient les éléments, de la taille qu'il
  faut, et qui peut grandir.

Le panier de la boutique
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/possession/src/lib.rs))
n'est qu'un `Vec<Ligne>`, et chaque ligne contient un `String` :

```rust
#[derive(Debug, Clone, Default)]
pub struct Panier {
    pub lignes: Vec<Ligne>,
}
```

La question que règle la possession : **qui libère le tampon du tas, et
quand ?** Libéré deux fois, il corrompt l'allocateur ; libéré trop tôt, il
laisse un pointeur vers une mémoire réutilisée ; jamais libéré, il fuit.
La réponse de Rust : celui qui **possède** la structure de la pile, et lui
seul, libère le tampon quand il sort de sa portée.

## Le déplacement

Valider le panier le transforme en commande. La fonction prend le panier
**par valeur** : elle en devient propriétaire.

```rust
impl Commande {
    pub fn depuis(numero: u32, panier: Panier) -> Commande {
        Commande { numero, lignes: panier.lignes }
    }
}
```

Le script [`demo.sh`](demo.sh) lance
[`src/bin/deplacement.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/possession/src/bin/deplacement.rs),
qui note l'adresse du tampon des lignes avant et après. Sortie :
[`resultats.txt`](resultats.txt).

```text
== 1. un seul propriétaire : le déplacement
-- cargo run --release --bin deplacement
-- taille sur la pile : Panier 24 octets, String 24 octets
   total du panier : 3050 centimes
-- après Commande::depuis(1042, panier)
   commande 1042 : 2 lignes
   lignes au même endroit du tas : true
-- let autre = nom; → autre = Moulin
```

Le tampon n'a pas bougé : un **déplacement** (*move*) copie les 24 octets de
la pile, et rien du tas. Les lignes ont simplement changé de propriétaire.
L'ancien propriétaire, `panier`, n'est plus utilisable : s'il l'était, deux
variables posséderaient le même tampon, et le libéreraient chacune à leur
tour.

## E0382 : utilisé après le déplacement

Le code qui réutilise le panier après l'avoir validé est refusé
([`refus/apres_deplacement.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/possession/refus/apres_deplacement.rs)) :

```text
-- rustc --edition 2024 refus/apres_deplacement.rs
error[E0382]: borrow of moved value: `panier`
  --> refus/apres_deplacement.rs:18:42
   |
15 |     let panier = Panier { lignes: vec!["Moulin".to_string()] };
   |         ------ move occurs because `panier` has type `Panier`, which does not implement the `Copy` trait
16 |     let commande = valider(panier);
   |                            ------ value moved here
17 |     println!("{} lignes commandées", commande.lignes.len());
18 |     println!("{} lignes dans le panier", panier.lignes.len());
   |                                          ^^^^^^^^^^^^^ value borrowed here after move
   |
note: consider changing this parameter type in function `valider` to borrow instead if owning the value isn't necessary
```

Le message raconte l'histoire : où la valeur a été créée, où elle a été
déplacée, où elle est utilisée ensuite. Il propose deux corrections, qui sont
les deux suites de ce chapitre et du suivant :

- **emprunter** au lieu de prendre (`&Panier`), si `valider` n'a pas besoin
  de posséder le panier : c'est le chapitre II.4 ;
- **cloner** le panier, si les deux doivent vraiment exister : c'est la
  [page suivante](../copie/).

Le déplacement guette aussi les boucles. Au second tour, la valeur est déjà
partie :

```text
-- rustc --edition 2024 refus/boucle.rs
error[E0382]: use of moved value: `lignes`
  --> refus/boucle.rs:10:17
   |
 7 |     let lignes = vec!["Moulin".to_string(), "Filtre".to_string()];
   |         ------ move occurs because `lignes` has type `Vec<String>`, which does not implement the `Copy` trait
 8 |     for entrepot in ["Lyon", "Lille"] {
   |     --------------------------------- inside of this loop
 9 |         println!("{entrepot}");
10 |         envoyer(lignes);
   |                 ^^^^^^ value moved here, in previous iteration of loop
```

> [!NOTE]
> En C++, `std::move` laisse l'objet d'origine dans un état « valide mais non
> spécifié », que l'on peut encore utiliser par erreur. En Rust, l'origine
> d'un déplacement n'est plus accessible du tout : l'erreur est attrapée à
> la compilation, pas en production.

## Ce que la possession apporte

Ce découpage en propriétaires uniques n'est pas qu'une contrainte. Il dit, dans
la signature d'une fonction, ce qu'elle fait de ce qu'on lui donne :

| Signature | Ce que la fonction fait du panier |
|---|---|
| `fn valider(panier: Panier)` | le **prend** : l'appelant ne l'a plus |
| `fn afficher(panier: &Panier)` | le **lit** : l'appelant le garde |
| `fn ajouter(panier: &mut Panier)` | le **modifie** : l'appelant le garde, modifié |

Les deux dernières formes, les emprunts, sont le sujet du chapitre II.4.
