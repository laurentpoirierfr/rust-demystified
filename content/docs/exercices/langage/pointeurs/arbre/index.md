---
title: "VI.12.3 L'arbre des catégories"
weight: 3
---

# VI.12.3 L'arbre des catégories

*Reprend le chapitre [II.12 Les pointeurs intelligents](../../../../langage/pointeurs/) · `Weak`, `upgrade`, comptes de références*

## L'énoncé

Écrire `Categorie`, qui possède ses sous-catégories et connaît sa catégorie parente, avec `racine(nom)`, `ajouter(parent, nom)`, et `chemin(&self) -> String`, qui rend le fil d'Ariane « Cuisine > Thé > Théières ». Libérer la racine doit libérer l'arbre.

## Les tests à faire passer

Ils sont dans [`src/vi12_pointeurs/arbre.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi12_pointeurs/arbre.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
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
```

{{% details title="Un indice" %}}
Si l'enfant tenait son parent par `Rc`, parent et enfant se tiendraient mutuellement, et aucun compte ne retomberait à zéro. `Rc::downgrade` donne un `Weak`, et `upgrade()` rend un `Option<Rc<_>>`.
{{% /details %}}

{{% details title="La solution" %}}
```rust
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
```

Le parent possède ses enfants : `Rc` dans le vecteur. L'enfant ne fait que regarder son parent : `Weak`, qui ne compte pas dans `strong_count`. Le second test lit les deux comptes : la racine a un propriétaire et un observateur. Quand la variable `cuisine` disparaît, la racine est libérée, son vecteur d'enfants avec elle, et `upgrade()` rend `None` chez l'enfant : son chemin n'est plus que « Thé ». Avec `Rc` des deux côtés, la racine aurait gardé un compte de 1 et l'arbre entier aurait fui, sans erreur ni avertissement.

Sortie du script [`demo.sh`](../regles/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi12_pointeurs::arbre::
   test vi12_pointeurs::arbre::tests::le_fil_d_ariane ... ok
   test vi12_pointeurs::arbre::tests::pas_de_fuite ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Un type qui se contient lui-même a une taille infinie (E0072) : `Box` met la partie récursive sur le tas, derrière un pointeur de taille fixe.
- `Rc` partage la propriété en comptant les propriétaires ; `RefCell` vérifie la règle des emprunts à l'exécution, et `try_borrow_mut` dit un conflit sans paniquer.
- Dans un arbre, le parent possède ses enfants par `Rc`, l'enfant regarde son parent par `Weak` : pas de cycle, donc pas de fuite.
