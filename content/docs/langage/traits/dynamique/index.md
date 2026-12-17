---
title: "II.8.2 dyn ou générique"
weight: 2
---

# II.8.2 `dyn` ou générique

## Deux façons d'utiliser un trait

Une fonction qui additionne les frais de plusieurs moyens de paiement peut
s'écrire de trois façons
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/traits/src/lib.rs)) :

```rust
pub fn total_frais<M: MoyenDePaiement>(moyens: &[M], montant: Centimes) -> u64 {
    moyens.iter().map(|m| m.frais(montant).0 as u64).sum()
}
```

```rust
pub fn total_frais_dyn(moyens: &[Box<dyn MoyenDePaiement>], montant: Centimes) -> u64 {
    moyens.iter().map(|m| m.frais(montant).0 as u64).sum()
}
```

- La version **générique** accepte une tranche de `M`, pour n'importe quel
  type `M` qui implémente le trait. Le compilateur en produit une copie par
  type utilisé (chapitre II.9) ; dans chacune, l'appel à `frais` est direct,
  et peut être intégré dans la boucle. En contrepartie, tous les éléments
  sont du même type.
- La version **dynamique** accepte des `Box<dyn MoyenDePaiement>` : des
  valeurs de types quelconques, rangées sur le tas. Le type exact n'est connu
  qu'à l'exécution ; l'appel passe par une table de fonctions, la **vtable**.

Un `&dyn MoyenDePaiement` est un **pointeur large** : l'adresse de la valeur
et celle de la vtable de son type.

```text
-- tailles : &Carte 8 octets, &dyn MoyenDePaiement 16 octets, Box<dyn MoyenDePaiement> 16 octets
```

La troisième façon n'utilise pas le trait pour choisir : une **énumération**
qui liste les moyens connus, et un `match` (chapitre II.6) :

```rust
pub enum Moyen {
    Carte(Carte),
    Virement(Virement),
    Bon(BonAchat),
}

impl Moyen {
    pub fn frais(&self, montant: Centimes) -> Centimes {
        match self {
            Moyen::Carte(c) => c.frais(montant),
            Moyen::Virement(v) => v.frais(montant),
            Moyen::Bon(b) => b.frais(montant),
        }
    }
}
```

## Le coût, mesuré

Le programme
[`src/bin/appels.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/traits/src/bin/appels.rs)
additionne les frais de 10 millions de cartes (commission de 0 à 19 pour
mille), puis de 10 millions de moyens mélangés. Meilleur de 5 passages, deux
exécutions. Sortie du script [`demo.sh`](../definir/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. dyn ou générique
-- cargo run --release --bin appels
-- 10000000 cartes
   générique : Vec<Carte>                   total  825500000 ·   16.0 ms
   dyn : Vec<Box<dyn MoyenDePaiement>>      total  825500000 ·   45.5 ms
   énumération : Vec<Moyen>                 total  825500000 ·   21.5 ms
-- 10000000 moyens mélangés : carte, virement, bon
   dyn : Vec<Box<dyn MoyenDePaiement>>      total  441833372 ·   55.9 ms
   énumération : Vec<Moyen>                 total  441833372 ·   21.3 ms
-- cargo run --release --bin appels
-- 10000000 cartes
   générique : Vec<Carte>                   total  825500000 ·   19.0 ms
   dyn : Vec<Box<dyn MoyenDePaiement>>      total  825500000 ·   43.6 ms
   énumération : Vec<Moyen>                 total  825500000 ·   20.4 ms
-- 10000000 moyens mélangés : carte, virement, bon
   dyn : Vec<Box<dyn MoyenDePaiement>>      total  441833372 ·   53.3 ms
   énumération : Vec<Moyen>                 total  441833372 ·   19.2 ms
```

| 10 millions d'appels à `frais` | Cartes | Moyens mélangés |
|---|---|---|
| générique | 16 à 19 ms | impossible : un seul type |
| énumération | 20 à 22 ms | 19 à 21 ms |
| `dyn` | 44 à 46 ms | 53 à 56 ms |

La version `dyn` est deux à trois fois plus lente. Deux causes s'ajoutent,
que cette mesure ne sépare pas : l'appel indirect par la vtable, qui empêche
d'intégrer `frais` dans la boucle, et le `Box` : chaque moyen est une
allocation séparée sur le tas, et la boucle saute d'une adresse à l'autre au
lieu de lire un tableau contigu. L'énumération garde les valeurs côte à côte
et un `match` que le compilateur voit en entier.

À l'échelle d'un appel, l'écart est de 3 ns. Pour payer une commande, il est
invisible. Il compte dans une boucle chaude sur des millions d'éléments.

| Quand l'utiliser | |
|---|---|
| **générique** | les éléments sont d'un même type, ou la fonction est appelée avec un type à la fois ; le plus rapide |
| **énumération** | l'ensemble des types est **fermé** et connu : le code de la boutique les liste tous |
| **`dyn Trait`** | l'ensemble est **ouvert** : des extensions, d'autres crates, des greffons ajoutent leurs propres types |

## La compatibilité `dyn`

Tous les traits ne peuvent pas servir d'objet trait. Une méthode qui rend
`Self` en est un exemple : derrière un `dyn MoyenDePaiement`, le type exact,
et donc sa taille, est inconnu ; on ne peut pas en rendre une valeur.

```text
-- rustc --edition 2024 refus/non_dyn.rs
error[E0038]: the trait `MoyenDePaiement` is not dyn compatible
  --> refus/non_dyn.rs:20:29
   |
20 |     let moyens: Vec<Box<dyn MoyenDePaiement>> = vec![Box::new(Carte)];
   |                             ^^^^^^^^^^^^^^^ `MoyenDePaiement` is not dyn compatible
   |
note: for a trait to be dyn compatible it needs to allow building a vtable
      for more information, visit <https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility>
  --> refus/non_dyn.rs:5:28
   |
 3 | trait MoyenDePaiement {
   |       --------------- this trait is not dyn compatible...
 4 |     fn nom(&self) -> String;
 5 |     fn dupliquer(&self) -> Self;
   |                            ^^^^ ...because method `dupliquer` references the `Self` type in its return type
```

Les méthodes génériques ont le même problème : la vtable devrait contenir une
version pour chaque type possible. On les réserve à un autre trait, ou on
leur ajoute `where Self: Sized`, qui les exclut de la vtable.
