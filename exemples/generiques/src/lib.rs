//! Chapitre II.9 : un dépôt générique pour les produits et les clients.

use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;

/// Un identifiant typé : un `Id<Produit>` ne se confond pas avec un
/// `Id<Client>`, même si les deux ne sont qu'un `u32` en mémoire.
pub struct Id<T> {
    pub valeur: u32,
    type_: PhantomData<T>,
}

impl<T> Id<T> {
    pub fn new(valeur: u32) -> Self {
        Id {
            valeur,
            type_: PhantomData,
        }
    }
}

// Écrits à la main : un derive exigerait T: Clone, T: Copy… sans raison.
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
impl<T> Eq for Id<T> {}
impl<T> PartialOrd for Id<T> {
    fn partial_cmp(&self, autre: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(autre))
    }
}
impl<T> Ord for Id<T> {
    fn cmp(&self, autre: &Self) -> std::cmp::Ordering {
        self.valeur.cmp(&autre.valeur)
    }
}
impl<T> fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "#{}", self.valeur)
    }
}

/// Ce qu'un dépôt demande à ce qu'il range.
pub trait Entite {
    /// Le nom de la sorte d'entité, pour les messages.
    const SORTE: &'static str;
    fn id(&self) -> Id<Self>
    where
        Self: Sized;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Produit {
    pub id: u32,
    pub nom: String,
    pub centimes: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Client {
    pub id: u32,
    pub nom: String,
    pub ville: String,
}

impl Entite for Produit {
    const SORTE: &'static str = "produit";
    fn id(&self) -> Id<Produit> {
        Id::new(self.id)
    }
}

impl Entite for Client {
    const SORTE: &'static str = "client";
    fn id(&self) -> Id<Client> {
        Id::new(self.id)
    }
}

/// Un dépôt en mémoire, pour n'importe quelle entité.
pub struct Depot<T: Entite> {
    elements: BTreeMap<Id<T>, T>,
}

impl<T: Entite> Default for Depot<T> {
    fn default() -> Self {
        Depot {
            elements: BTreeMap::new(),
        }
    }
}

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

    pub fn len(&self) -> usize {
        self.elements.len()
    }

    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    /// Les éléments qui satisfont un critère, passé en paramètre générique.
    pub fn filtrer<F>(&self, critere: F) -> Vec<&T>
    where
        F: Fn(&T) -> bool,
    {
        self.elements.values().filter(|e| critere(e)).collect()
    }
}

/// Une méthode de plus, seulement pour les entités affichables : un bloc
/// `impl` conditionnel.
impl<T: Entite + fmt::Debug> Depot<T> {
    pub fn inventaire(&self) -> String {
        self.elements
            .values()
            .map(|e| format!("{e:?}"))
            .collect::<Vec<_>>()
            .join("\n   ")
    }
}

/// Le plus grand de deux éléments comparables.
pub fn plus_grand<T: PartialOrd>(a: T, b: T) -> T {
    if a >= b { a } else { b }
}
