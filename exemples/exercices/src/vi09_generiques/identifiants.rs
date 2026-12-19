//! VI.9.3 : des identifiants typés, avec un paramètre fantôme.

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
