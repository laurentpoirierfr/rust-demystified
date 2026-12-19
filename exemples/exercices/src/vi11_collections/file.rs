//! VI.11.2 : préparer les commandes, les plus urgentes d'abord.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Une commande à préparer : l'heure limite d'expédition, en minutes, et son numéro.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct APreparer {
    pub limite: u32,
    pub numero: u32,
}

/// Les numéros des commandes, de l'heure limite la plus proche à la plus
/// lointaine ; à heure égale, le plus petit numéro d'abord.
pub fn ordre_de_preparation(commandes: Vec<APreparer>) -> Vec<u32> {
    // `BinaryHeap` sort le plus grand : `Reverse` en fait le plus petit.
    let mut tas: BinaryHeap<Reverse<APreparer>> = commandes.into_iter().map(Reverse).collect();
    let mut ordre = Vec::with_capacity(tas.len());
    while let Some(Reverse(c)) = tas.pop() {
        ordre.push(c.numero);
    }
    ordre
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_plus_urgentes_d_abord() {
        let commandes = vec![
            APreparer {
                limite: 17 * 60,
                numero: 1,
            },
            APreparer {
                limite: 12 * 60,
                numero: 2,
            },
            APreparer {
                limite: 17 * 60,
                numero: 0,
            },
            APreparer {
                limite: 9 * 60,
                numero: 3,
            },
        ];
        assert_eq!(ordre_de_preparation(commandes), [3, 2, 0, 1]);
    }
}
