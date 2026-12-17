---
title: "II.12.3 Les cycles et Weak"
weight: 3
---

# II.12.3 Les cycles et `Weak`

## Un arbre qui fuit

Chaque catégorie possède ses enfants, et connaît son parent. Première
version : le lien vers le parent est un `Rc`, comme le lien vers les
enfants ([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/pointeurs/src/lib.rs)) :

```rust
pub struct CategorieFuyante {
    pub nom: String,
    pub parent: RefCell<Option<Rc<CategorieFuyante>>>,
    pub enfants: RefCell<Vec<Rc<CategorieFuyante>>>,
}
```

```rust
    pub fn ajouter(parent: &Rc<Self>, enfant: Rc<Self>) {
        *enfant.parent.borrow_mut() = Some(Rc::clone(parent));
        parent.enfants.borrow_mut().push(enfant);
    }
```

Le type implémente `Drop`, qui compte les catégories libérées. Le programme
[`src/bin/cycles.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/pointeurs/src/bin/cycles.rs)
construit Cuisine › Café › Moulins dans un bloc, puis sort du bloc. Sortie
du script [`demo.sh`](../boite/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 3. les cycles et Weak
-- cargo run --release --bin cycles
-- avec un parent Rc
   strong_count : Cuisine 2, Café 3
   fin du bloc : les trois variables sont détruites
   catégories libérées : 0 sur 3
-- 100 000 arbres de 3 catégories, avec un parent Rc
   catégories libérées : 0 sur 300000
```

Café a trois propriétaires : la variable `cafe`, la liste des enfants de
Cuisine, et le lien parent de Moulins. À la fin du bloc, les variables
disparaissent, et les compteurs tombent à 1, pas à 0 : Cuisine est tenue
par le lien parent de Café, Café par celui de Moulins, et chacun tient
l'autre. Plus rien n'est accessible, et rien n'est libéré. Sur 100 000
arbres, aucune des 300 000 catégories ne l'est : un programme qui
reconstruit l'arbre à chaque modification du catalogue perd de la mémoire
indéfiniment.

C'est la limite du comptage de références, en Rust comme en Swift ou en
Python (qui ajoute un ramasse-miettes pour les cycles). Le ramasse-miettes
de Java ou de Go, lui, retrouve les cycles inaccessibles.

> [!IMPORTANT]
> Une fuite de mémoire n'est pas une erreur de sûreté pour Rust :
> `Rc` en cycle, `Box::leak` ou `mem::forget` compilent sans `unsafe`. Rust
> garantit qu'on ne lit jamais une mémoire libérée, pas que toute mémoire
> sera libérée.

## `Weak` : un lien qui ne possède pas

`Rc::downgrade` crée un `Weak<T>` : une référence comptée à part, qui
n'empêche pas la libération. Pour s'en servir, `upgrade()` rend un
`Option<Rc<T>>` : `Some` si la valeur existe encore, `None` sinon.

Dans un arbre, la règle est simple : **le parent possède ses enfants, l'enfant
ne possède pas son parent**.

```rust
pub struct Categorie {
    pub nom: String,
    pub parent: RefCell<Weak<Categorie>>,
    pub enfants: RefCell<Vec<Rc<Categorie>>>,
}
```

```rust
    pub fn ajouter(parent: &Rc<Self>, enfant: Rc<Self>) {
        *enfant.parent.borrow_mut() = Rc::downgrade(parent);
        parent.enfants.borrow_mut().push(enfant);
    }
```

Le chemin remonte les parents tant qu'ils existent :

```rust
    pub fn chemin(&self) -> String {
        match self.parent.borrow().upgrade() {
            Some(parent) => format!("{} › {}", parent.chemin(), self.nom),
            None => self.nom.clone(),
        }
    }
```

```text
-- avec un parent Weak
   chemin : Cuisine › Café › Moulins
   Café : strong_count 2, weak_count 1
   après drop(cuisine) : chemin de Moulins = Café › Moulins
   catégories libérées : 3 sur 3
-- 100 000 arbres de 3 catégories, avec un parent Weak
   catégories libérées : 300000 sur 300000
```

- Café a deux propriétaires (la variable et Cuisine) et un lien faible
  (Moulins).
- Après `drop(cuisine)`, Cuisine est libérée : seul le lien faible de Café
  la désignait. Le chemin de Moulins s'arrête à Café, au lieu de lire une
  mémoire libérée.
- Toutes les catégories sont libérées.

## Ce qu'il faut retenir du chapitre

- **`Box<T>`** : une valeur sur le tas, un seul propriétaire. Elle rend
  possibles les types récursifs (E0072) ; elle pèse 8 octets, et
  `Option<Box<T>>` aussi.
- **`Rc<T>`** : plusieurs propriétaires, en lecture seule (E0594), dans un
  seul thread (E0277).
- **`RefCell<T>`** : modifier à travers un accès partagé, avec les règles
  d'emprunt vérifiées à l'exécution. Une violation panique : dernier
  recours.
- **Un cycle de `Rc` n'est jamais libéré** : 0 catégorie sur 300 000.
  Une fuite n'est pas une erreur de sûreté.
- **`Weak<T>`** pour les liens qui ne possèdent pas : le parent possède ses
  enfants, l'enfant ne possède pas son parent. 300 000 sur 300 000.
