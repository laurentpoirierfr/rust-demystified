//! VI.10.2 : un itérateur paresseux, et le premier produit qui convient.

use std::cell::Cell;

/// Le premier produit en stock sous un prix donné, en comptant les
/// consultations du stock, qui coûtent un appel à l'entrepôt.
pub fn premier_disponible<'a>(
    produits: &'a [(&'a str, u64)],
    prix_max: u64,
    stock: impl Fn(&str) -> u32,
    appels: &Cell<u32>,
) -> Option<&'a str> {
    produits
        .iter()
        .filter(|(_, prix)| *prix <= prix_max)
        .find(|(nom, _)| {
            appels.set(appels.get() + 1);
            stock(nom) > 0
        })
        .map(|(nom, _)| *nom)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRODUITS: [(&str, u64); 5] = [
        ("théière", 4590),
        ("tasse", 890),
        ("filtre", 390),
        ("moulin", 3490),
        ("bougie", 1890),
    ];

    fn stock(nom: &str) -> u32 {
        if nom == "tasse" { 0 } else { 3 }
    }

    #[test]
    fn s_arrete_au_premier() {
        let appels = Cell::new(0);
        assert_eq!(
            premier_disponible(&PRODUITS, 1000, stock, &appels),
            Some("filtre")
        );
        // « tasse » puis « filtre » : l'entrepôt n'est pas consulté pour les autres.
        assert_eq!(appels.get(), 2);
    }

    #[test]
    fn rien_sous_ce_prix() {
        let appels = Cell::new(0);
        assert_eq!(premier_disponible(&PRODUITS, 100, stock, &appels), None);
        assert_eq!(appels.get(), 0);
    }
}
