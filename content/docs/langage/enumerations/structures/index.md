---
title: "II.6.1 Les structures"
weight: 1
---

# II.6.1 Les structures

## Champs nommés et méthodes

Une structure regroupe des champs nommés. Ses fonctions se déclarent à part,
dans un bloc `impl`
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/enumerations/src/lib.rs)) :

```rust
#[derive(Debug, Clone)]
pub struct Ligne {
    pub produit: String,
    pub quantite: u32,
    pub prix: Centimes,
}

impl Ligne {
    pub fn new(produit: &str, quantite: u32, prix: Centimes) -> Ligne {
        Ligne {
            produit: produit.to_string(),
            quantite,
            prix,
        }
    }

    pub fn montant(&self) -> Centimes {
        self.prix * self.quantite
    }
}
```

- `new` est une **fonction associée** : elle n'a pas de `self`, et s'appelle
  `Ligne::new(…)`. Le nom `new` n'est qu'une convention ; Rust n'a pas de
  constructeur spécial.
- `montant` est une **méthode** : son premier paramètre est `self`, et elle
  s'appelle `ligne.montant()`. Comme pour les fonctions, `self` se prend par
  valeur, par `&self` ou par `&mut self`, selon ce que la méthode fait de la
  ligne (chapitres II.3 et II.4).
- `quantite,` seul, est un raccourci pour `quantite: quantite`.

Les données et le comportement sont séparés : la structure ne déclare que
ses champs, et autant de blocs `impl` que l'on veut ajoutent des fonctions.
Il n'y a pas d'héritage ; le partage de comportement entre types passe par
les **traits** (chapitre II.8). `#[derive(Debug, Clone)]` en est un premier
usage : il fait écrire au compilateur l'affichage de débogage et la
duplication.

## `Centimes` : un type pour ne pas se tromper

Un prix et une quantité sont tous deux des `u32`. Une fonction
`montant(quantite: u32, prix: u32)` appelée avec les arguments inversés
compilerait, et calculerait… la même chose, par chance. Mais
`remise(prix: u32, pourcentage: u32)` inversée donnerait un résultat faux,
sans que rien ne le signale.

Une **structure tuple** à un seul champ donne un nom et un type distinct à
une valeur, sans rien coûter :

```rust
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct Centimes(pub u32);
```

Le script [`demo.sh`](demo.sh) fait compiler un appel aux arguments inversés
([`refus/melange.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/enumerations/refus/melange.rs)).
Sortie : [`resultats.txt`](resultats.txt).

```text
== 1. les structures
-- rustc --edition 2024 refus/melange.rs
error[E0308]: arguments to this function are incorrect
  --> refus/melange.rs:12:17
   |
12 |     let total = montant(prix, quantite);
   |                 ^^^^^^^ ----  -------- expected `Centimes`, found `{integer}`
   |                         |
   |                         expected `u32`, found `Centimes`
…
help: swap these arguments
   |
12 -     let total = montant(prix, quantite);
12 +     let total = montant(quantite, prix);
```

Le compilateur voit l'inversion, et propose de rétablir l'ordre. On appelle
ce motif un **nouveau type** (*newtype*). Il n'occupe pas plus de place que
le `u32` qu'il contient (voir la [page suivante](../etats/)) : la distinction
n'existe qu'à la compilation.

En contrepartie, `Centimes` ne sait rien faire tant qu'on ne le lui a pas
appris. Additionner deux montants, ou multiplier un prix par une quantité,
demande d'implémenter les traits d'opérateurs :

```rust
impl Mul<u32> for Centimes {
    type Output = Centimes;
    fn mul(self, quantite: u32) -> Centimes {
        Centimes(self.0 * quantite)
    }
}
```

On n'implémente que les opérations qui ont un sens. `Centimes * u32` en a
un ; `Centimes * Centimes`, des « centimes carrés », n'en a pas, et reste
refusé.

## Les trois formes de structure

| Forme | Exemple | Accès |
|---|---|---|
| champs nommés | `struct Ligne { produit: String, quantite: u32 }` | `ligne.quantite` |
| tuple | `struct Centimes(u32);` | `montant.0` |
| unité, sans champ | `struct Gratuit;` | aucun ; le type seul porte l'information |

La structure unité sert surtout de marqueur, pour implémenter un trait sur un
type qui n'a pas de données.
