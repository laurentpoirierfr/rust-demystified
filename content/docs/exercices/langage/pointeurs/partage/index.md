---
title: "VI.12.2 Un stock, deux paniers"
weight: 2
---

# VI.12.2 Un stock, deux paniers

*Reprend le chapitre [II.12 Les pointeurs intelligents](../../../../langage/pointeurs/) · `Rc`, `RefCell`, `try_borrow_mut`*

## L'énoncé

Deux paniers ouverts puisent dans le même stock. Écrire `Panier::new(stock: &Rc<RefCell<u32>>)`, `ajouter(&mut self) -> bool` qui prend un article s'il en reste, et `Drop` qui rend les articles d'un panier abandonné.

## Les tests à faire passer

Ils sont dans [`src/vi12_pointeurs/partage.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi12_pointeurs/partage.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deux_paniers_un_stock() {
        let stock = Rc::new(RefCell::new(3));
        let mut ana = Panier::new(&stock);
        let mut ben = Panier::new(&stock);
        assert_eq!(Rc::strong_count(&stock), 3);
        assert!(ana.ajouter() && ana.ajouter() && ben.ajouter());
        assert!(!ben.ajouter());
        assert_eq!(*stock.borrow(), 0);
        drop(ana);
        assert_eq!(*stock.borrow(), 2);
        assert_eq!(Rc::strong_count(&stock), 2);
    }

    #[test]
    fn une_ecriture_pendant_une_lecture() {
        let stock = Rc::new(RefCell::new(3));
        let lecture = stock.borrow();
        // La règle des emprunts est vérifiée à l'exécution : pas d'écriture
        // pendant une lecture. `try_borrow_mut` le dit sans paniquer.
        assert!(stock.try_borrow_mut().is_err());
        drop(lecture);
        assert!(stock.try_borrow_mut().is_ok());
    }
}
```

{{% details title="Un indice" %}}
`Rc::clone` ajoute un propriétaire sans copier le stock. `borrow_mut()` rend un garde qui permet d'écrire, et libère l'emprunt quand il sort de la portée.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::cell::RefCell;
use std::rc::Rc;

/// Un panier qui puise dans un stock partagé avec d'autres paniers.
pub struct Panier {
    stock: Rc<RefCell<u32>>,
    pub articles: u32,
}

impl Panier {
    pub fn new(stock: &Rc<RefCell<u32>>) -> Self {
        Panier {
            stock: Rc::clone(stock),
            articles: 0,
        }
    }

    /// Prend un article si le stock le permet.
    pub fn ajouter(&mut self) -> bool {
        let mut stock = self.stock.borrow_mut();
        if *stock == 0 {
            return false;
        }
        *stock -= 1;
        self.articles += 1;
        true
    }
}

impl Drop for Panier {
    /// Un panier abandonné rend ses articles.
    fn drop(&mut self) {
        *self.stock.borrow_mut() += self.articles;
    }
}
```

Le stock a trois propriétaires (la variable et les deux paniers), et `Rc::strong_count` le montre ; il est libéré quand le dernier disparaît. `Rc` ne donne que des références partagées : `RefCell` permet d'écrire quand même, en vérifiant à l'exécution qu'aucune lecture n'est en cours. Le second test montre cette vérification : `try_borrow_mut` échoue tant que la lecture vit. Avec `borrow_mut`, ce serait une panique, l'équivalent à l'exécution de l'erreur E0502. `Rc` n'est pas `Send` : pour des paniers sur plusieurs fils, il faudrait `Arc<Mutex<_>>` (chapitre II.13).

Sortie du script [`demo.sh`](../regles/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi12_pointeurs::partage::
   test vi12_pointeurs::partage::tests::deux_paniers_un_stock ... ok
   test vi12_pointeurs::partage::tests::une_ecriture_pendant_une_lecture ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
