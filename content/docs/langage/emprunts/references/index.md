---
title: "II.4.1 Lire et modifier sans prendre"
weight: 1
---

# II.4.1 Lire et modifier sans prendre

## `&T` : lire

Une fonction qui calcule le total n'a pas besoin de posséder le panier : elle
l'**emprunte** en lecture
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/emprunts/src/lib.rs)) :

```rust
pub fn total(panier: &Panier) -> u32 {
    panier.lignes.iter().map(|l| l.quantite * l.centimes).sum()
}
```

L'appel s'écrit `total(&panier)` : le `&` se voit aussi chez l'appelant, qui
sait que son panier ne sera ni pris ni modifié. Après l'appel, il l'a
toujours. C'est la correction de l'erreur E0382 du
[chapitre II.3](../../possession/proprietaire/), quand la fonction n'avait pas
besoin de posséder la valeur.

## `&mut T` : modifier

Pour modifier, l'emprunt est **exclusif**, `&mut` :

```rust
pub fn ajouter(panier: &mut Panier, produit: &str, quantite: u32, centimes: u32) {
    panier.lignes.push(Ligne { produit: produit.to_string(), quantite, centimes });
}
```

Il faut trois choses : la liaison déclarée `let mut panier`, le paramètre
`&mut Panier`, et l'appel `ajouter(&mut panier, …)`. Une modification ne
passe jamais inaperçue, ni dans la signature, ni à l'appel.

Le script [`demo.sh`](demo.sh) lance
[`src/bin/references.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/emprunts/src/bin/references.rs).
Sortie : [`resultats.txt`](resultats.txt).

```text
== 1. lire et modifier sans prendre
-- cargo run --bin references
-- deux emprunts partagés
   total 6520 centimes, 4 articles
-- après ajouter(&mut panier, …)
   total 6540 centimes, 5 articles
-- ligne la plus chère : 1 × Moulin
-- taille d'une référence : &Panier 8 octets, &u32 8 octets, &str 16 octets
```

## Ce qu'est une référence

À l'exécution, une référence est une **adresse** : 8 octets, quelle que soit
la taille de la valeur empruntée. Passer `&panier` ne copie rien du panier.
Certaines références portent en plus une longueur : `&str`, une tranche de
chaîne, fait 16 octets, l'adresse du premier octet et le nombre d'octets.

Ce qui distingue une référence Rust d'un pointeur C se passe à la
compilation. Le compilateur garantit qu'une référence :

- n'est **jamais nulle** : l'absence de valeur s'écrit `Option<&T>` ;
- pointe toujours vers une valeur **vivante** : la valeur ne peut pas être
  libérée, ni déplacée, tant qu'elle est empruntée (chapitre II.5) ;
- respecte la **règle des emprunts** de la [page suivante](../regle/).

Aucune de ces garanties ne coûte à l'exécution : il n'y a ni compteur de
références, ni vérification.

## Rendre une référence

Une fonction peut rendre une référence vers une partie de ce qu'elle a
emprunté :

```rust
pub fn plus_chere(panier: &Panier) -> Option<&Ligne> {
    panier.lignes.iter().max_by_key(|l| l.quantite * l.centimes)
}
```

La ligne rendue n'est pas copiée : c'est une adresse dans le vecteur du
panier. Le compilateur relie donc les deux emprunts : tant que la référence
rendue est utilisée, le panier reste emprunté, et ne peut être ni modifié ni
libéré. C'est le sujet des durées de vie, au chapitre II.5.

| Paramètre | L'appelant écrit | La fonction peut | L'appelant, après |
|---|---|---|---|
| `Panier` | `f(panier)` | tout, et le garder | ne l'a plus |
| `&Panier` | `f(&panier)` | le lire | l'a toujours |
| `&mut Panier` | `f(&mut panier)` | le lire et le modifier | l'a toujours, modifié |
