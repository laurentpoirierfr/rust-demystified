---
title: "II.9.1 Fonctions et types génériques"
weight: 1
---

# II.9.1 Fonctions et types génériques

## Une fonction générique

([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/generiques/src/lib.rs))

```rust
pub fn plus_grand<T: PartialOrd>(a: T, b: T) -> T {
    if a >= b { a } else { b }
}
```

`<T: PartialOrd>` déclare un **paramètre de type** `T`, avec une
**contrainte** : `T` doit implémenter `PartialOrd`, le trait de `>=`. La même
fonction sert aux prix et aux noms. Sortie du script [`demo.sh`](demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- plus_grand(3490, 2450) = 3490
-- plus_grand("Moulin", "Filtre") = Moulin
```

Sans la contrainte, le compilateur refuse le corps de la fonction, **avant
même** de savoir avec quels types elle sera appelée :

```text
-- rustc --edition 2024 refus/sans_contrainte.rs
error[E0369]: binary operation `>=` cannot be applied to type `T`
 --> refus/sans_contrainte.rs:3:10
  |
3 |     if a >= b { a } else { b }
  |        - ^^ - T
  |        |
  |        T
  |
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
2 | fn plus_grand<T: std::cmp::PartialOrd>(a: T, b: T) -> T {
  |                ++++++++++++++++++++++
```

C'est la différence avec les templates de C++ : un template n'est vérifié
qu'à chaque utilisation, et une erreur apparaît au fond de son code, dans un
message de plusieurs écrans. En Rust, la signature dit tout ce que la
fonction utilise de `T`, et l'erreur est signalée là où elle est :
dans la fonction, ou à l'appel si le type ne convient pas.

## Un type générique

Le dépôt range des entités dans une table, quelle que soit leur sorte :

```rust
pub struct Depot<T: Entite> {
    elements: BTreeMap<Id<T>, T>,
}
```

```rust
impl<T: Entite> Depot<T> {
    pub fn ajouter(&mut self, element: T) -> Id<T> {
        let id = element.id();
        self.elements.insert(id, element);
        id
    }

    pub fn trouver(&self, id: Id<T>) -> Result<&T, String> {
        self.elements
            .get(&id)
            .ok_or_else(|| format!("{} {:?} introuvable", T::SORTE, id))
    }
```

`impl<T: Entite> Depot<T>` se lit : « pour tout `T` qui est une entité,
voici les méthodes de `Depot<T>` ». La méthode `filtrer` prend elle-même un
paramètre générique, le critère, une fermeture (chapitre II.10).

Le programme
[`src/bin/depot.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/generiques/src/bin/depot.rs)
crée un dépôt de produits et un dépôt de clients :

```text
== 1. fonctions et types génériques
-- cargo run --release --bin depot
-- 3 produits, 2 clients
   produit #1 : Moulin
   client #1 : Alice
   produit #9 introuvable
   client #9 introuvable
-- produits à plus de 10 € : ["Moulin", "Théière"]
-- clients à Lyon : ["Alice"]
```

Le type se précise de trois façons : par une annotation
(`let produits: Depot<Produit>`), par le « turbofish »
(`Depot::<Client>::default()`), ou par inférence, quand l'utilisation suffit
à le déduire.
