//! VI.12.2 : un stock partagé entre deux paniers, `Rc<RefCell<_>>`.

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
