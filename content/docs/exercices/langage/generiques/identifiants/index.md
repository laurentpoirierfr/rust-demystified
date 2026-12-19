---
title: "VI.9.3 Des identifiants qu'on ne mélange pas"
weight: 3
---

# VI.9.3 Des identifiants qu'on ne mélange pas

*Reprend le chapitre [II.9 Les génériques](../../../../langage/generiques/) · `PhantomData`, implémentations à la main*

## L'énoncé

Un client numéro 7 et un produit numéro 42 sont deux `u32`. Avec un paramètre fantôme, ils deviennent deux types :

```text
-- rustc --edition 2024 refus/vi09_identifiants.rs
error[E0308]: arguments to this function are incorrect
  --> refus/vi09_identifiants.rs:23:20
   |
23 |     println!("{}", commander(produit, client));
   |                    ^^^^^^^^^ -------  ------ expected `Id<Produit>`, found `Id<Client>`
   |                              |
   |                              expected `Id<Client>`, found `Id<Produit>`
   |
note: function defined here
  --> refus/vi09_identifiants.rs:16:4
   |
16 | fn commander(client: Id<Client>, produit: Id<Produit>) -> u32 {
   |    ^^^^^^^^^
help: swap these arguments
   |
23 -     println!("{}", commander(produit, client));
23 +     println!("{}", commander(client, produit));
   |
```

Écrire `Id<T>` avec `new`, `valeur`, la copie, l'égalité et `Debug`, sans rien exiger de `T`, et `commander(client: Id<Client>, produit: Id<Produit>) -> String`.

## Les tests à faire passer

Ils sont dans [`src/vi09_generiques/identifiants.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi09_generiques/identifiants.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ne_coute_rien() {
        assert_eq!(
            std::mem::size_of::<Id<Produit>>(),
            std::mem::size_of::<u32>()
        );
    }

    #[test]
    fn copie_et_egalite_sans_exiger_rien_de_t() {
        let p: Id<Produit> = Id::new(42);
        let q = p;
        assert_eq!(p, q);
        assert_eq!(commander(Id::new(7), p), "client 7 → produit 42");
    }
}
```

{{% details title="Un indice" %}}
Essayer d'abord `#[derive(Clone, Copy, PartialEq, Debug)]`, puis comparer deux `Id<Produit>` : le compilateur exige que `Produit` soit `PartialEq`. Pourquoi ?
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::fmt;
use std::marker::PhantomData;

pub struct Produit;
pub struct Client;

/// Un identifiant d'entité `T` : un `u32`, et un type que le compilateur
/// vérifie. `PhantomData<T>` ne prend aucune place.
pub struct Id<T> {
    valeur: u32,
    _entite: PhantomData<T>,
}

impl<T> Id<T> {
    pub fn new(valeur: u32) -> Self {
        Id {
            valeur,
            _entite: PhantomData,
        }
    }

    pub fn valeur(self) -> u32 {
        self.valeur
    }
}

// Écrits à la main : `#[derive(Clone, Copy, PartialEq)]` exigerait que `T`
// lui-même soit `Clone`, `Copy` et `PartialEq`, ce que `Produit` n'est pas.
impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Id<T> {}
impl<T> PartialEq for Id<T> {
    fn eq(&self, autre: &Self) -> bool {
        self.valeur == autre.valeur
    }
}
impl<T> fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Id({})", self.valeur)
    }
}

/// Une commande lie un client à un produit, sans risque de les inverser.
pub fn commander(client: Id<Client>, produit: Id<Produit>) -> String {
    format!("client {} → produit {}", client.valeur(), produit.valeur())
}
```

`PhantomData<T>` ne prend aucune place (le premier test le vérifie) : un `Id<Produit>` est un `u32` en mémoire, mais un type à part pour le compilateur, qui refuse de le passer à la place d'un `Id<Client>`. `derive` ajoute, par prudence, la contrainte `T: Clone` à `impl Clone for Id<T>`, et ainsi de suite : il ne regarde pas que `T` n'apparaît que dans un `PhantomData`. Écrites à la main, les quatre implémentations ne demandent rien à `T`, et les marqueurs `Produit` et `Client` restent de simples structures vides.

Sortie du script [`demo.sh`](../moins-cher/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi09_generiques::identifiants::
   test vi09_generiques::identifiants::tests::copie_et_egalite_sans_exiger_rien_de_t ... ok
   test vi09_generiques::identifiants::tests::ne_coute_rien ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Un paramètre `T` sans contrainte ne permet presque rien (E0369) : chaque opération utilisée doit être demandée par un trait, et la signature dit exactement ce qu'elle exige.
- Un bloc `impl<T: Display>` ajoute des méthodes seulement pour certains `T` : le type reste utilisable pour tous, avec moins de méthodes.
- `PhantomData<T>` donne un type distinct à des valeurs identiques en mémoire ; `derive` ajoute des contraintes sur `T`, qu'une implémentation écrite à la main évite.
