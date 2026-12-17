//! Chapitre II.12 : l'arbre des catégories.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

thread_local! {
    /// Nombre de catégories libérées, pour voir les fuites.
    pub static LIBEREES: Cell<usize> = const { Cell::new(0) };
}

pub fn liberees() -> usize {
    LIBEREES.with(|c| c.get())
}

/// Une catégorie dont le parent est un `Rc` : chaque lien parent-enfant est
/// un cycle, et l'arbre n'est jamais libéré.
pub struct CategorieFuyante {
    pub nom: String,
    pub parent: RefCell<Option<Rc<CategorieFuyante>>>,
    pub enfants: RefCell<Vec<Rc<CategorieFuyante>>>,
}

impl Drop for CategorieFuyante {
    fn drop(&mut self) {
        LIBEREES.with(|c| c.set(c.get() + 1));
    }
}

impl CategorieFuyante {
    pub fn new(nom: &str) -> Rc<Self> {
        Rc::new(CategorieFuyante {
            nom: nom.to_string(),
            parent: RefCell::new(None),
            enfants: RefCell::new(Vec::new()),
        })
    }

    pub fn ajouter(parent: &Rc<Self>, enfant: Rc<Self>) {
        *enfant.parent.borrow_mut() = Some(Rc::clone(parent));
        parent.enfants.borrow_mut().push(enfant);
    }
}

/// La même, avec un parent `Weak` : le lien vers le haut ne possède pas.
pub struct Categorie {
    pub nom: String,
    pub parent: RefCell<Weak<Categorie>>,
    pub enfants: RefCell<Vec<Rc<Categorie>>>,
}

impl Drop for Categorie {
    fn drop(&mut self) {
        LIBEREES.with(|c| c.set(c.get() + 1));
    }
}

impl Categorie {
    pub fn new(nom: &str) -> Rc<Self> {
        Rc::new(Categorie {
            nom: nom.to_string(),
            parent: RefCell::new(Weak::new()),
            enfants: RefCell::new(Vec::new()),
        })
    }

    pub fn ajouter(parent: &Rc<Self>, enfant: Rc<Self>) {
        *enfant.parent.borrow_mut() = Rc::downgrade(parent);
        parent.enfants.borrow_mut().push(enfant);
    }

    /// Le chemin depuis la racine : « Cuisine › Café › Moulins ».
    pub fn chemin(&self) -> String {
        match self.parent.borrow().upgrade() {
            Some(parent) => format!("{} › {}", parent.chemin(), self.nom),
            None => self.nom.clone(),
        }
    }
}
