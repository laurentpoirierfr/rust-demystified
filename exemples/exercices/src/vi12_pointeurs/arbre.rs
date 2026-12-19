//! VI.12.3 : l'arbre des catégories, avec `Weak` vers le parent.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// Une catégorie connaît ses enfants (elle les possède) et son parent
/// (sans le posséder, pour ne pas créer de cycle).
pub struct Categorie {
    pub nom: String,
    parent: RefCell<Weak<Categorie>>,
    enfants: RefCell<Vec<Rc<Categorie>>>,
}

impl Categorie {
    pub fn racine(nom: &str) -> Rc<Categorie> {
        Rc::new(Categorie {
            nom: nom.into(),
            parent: RefCell::new(Weak::new()),
            enfants: RefCell::new(Vec::new()),
        })
    }

    /// Crée une sous-catégorie de `parent`.
    pub fn ajouter(parent: &Rc<Categorie>, nom: &str) -> Rc<Categorie> {
        let enfant = Categorie::racine(nom);
        *enfant.parent.borrow_mut() = Rc::downgrade(parent);
        parent.enfants.borrow_mut().push(Rc::clone(&enfant));
        enfant
    }

    /// « Cuisine > Thé > Théières ».
    pub fn chemin(&self) -> String {
        match self.parent.borrow().upgrade() {
            Some(p) => format!("{} > {}", p.chemin(), self.nom),
            None => self.nom.clone(),
        }
    }

    pub fn nombre_enfants(&self) -> usize {
        self.enfants.borrow().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_fil_d_ariane() {
        let cuisine = Categorie::racine("Cuisine");
        let the = Categorie::ajouter(&cuisine, "Thé");
        let theieres = Categorie::ajouter(&the, "Théières");
        assert_eq!(theieres.chemin(), "Cuisine > Thé > Théières");
        assert_eq!(cuisine.nombre_enfants(), 1);
    }

    #[test]
    fn pas_de_fuite() {
        let cuisine = Categorie::racine("Cuisine");
        let the = Categorie::ajouter(&cuisine, "Thé");
        // `the` est tenu par `cuisine` et par la variable ; `cuisine`, seulement par la variable.
        assert_eq!(
            (Rc::strong_count(&cuisine), Rc::weak_count(&cuisine)),
            (1, 1)
        );
        assert_eq!(Rc::strong_count(&the), 2);
        drop(cuisine);
        // La racine est libérée : son enfant n'a plus de parent, et n'est plus
        // tenu que par la variable.
        assert_eq!(the.chemin(), "Thé");
        assert_eq!(Rc::strong_count(&the), 1);
    }
}
