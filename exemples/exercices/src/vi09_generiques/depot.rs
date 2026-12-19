//! VI.9.2 : un dépôt générique, et des méthodes réservées à certains types.

use std::fmt::Display;

/// Des éléments numérotés à l'insertion.
pub struct Depot<T> {
    elements: Vec<T>,
}

impl<T> Default for Depot<T> {
    fn default() -> Self {
        Depot {
            elements: Vec::new(),
        }
    }
}

impl<T> Depot<T> {
    /// Le nombre maximal d'éléments d'un dépôt.
    pub const CAPACITE: usize = 1000;

    /// Range un élément et rend son numéro, ou le rend s'il n'y a plus de place.
    pub fn ajouter(&mut self, element: T) -> Result<usize, T> {
        if self.elements.len() >= Self::CAPACITE {
            return Err(element);
        }
        self.elements.push(element);
        Ok(self.elements.len() - 1)
    }

    pub fn get(&self, numero: usize) -> Option<&T> {
        self.elements.get(numero)
    }
}

/// Seulement pour les éléments qui s'affichent.
impl<T: Display> Depot<T> {
    pub fn inventaire(&self) -> String {
        self.elements
            .iter()
            .enumerate()
            .map(|(i, e)| format!("{i} : {e}"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::Depot;

    #[test]
    fn ajouter_et_retrouver() {
        let mut d = Depot::default();
        assert_eq!(d.ajouter("moulin"), Ok(0));
        assert_eq!(d.ajouter("théière"), Ok(1));
        assert_eq!(d.get(1), Some(&"théière"));
        assert_eq!(d.inventaire(), "0 : moulin\n1 : théière");
    }

    #[test]
    fn plein() {
        let mut d = Depot::default();
        for i in 0..Depot::<u32>::CAPACITE {
            d.ajouter(i as u32).unwrap();
        }
        assert_eq!(d.ajouter(7), Err(7));
    }

    #[test]
    fn meme_sans_display() {
        // Un type sans `Display` : le dépôt marche, sans `inventaire`.
        struct Secret;
        let mut d = Depot::default();
        assert_eq!(d.ajouter(Secret).ok(), Some(0));
    }
}
