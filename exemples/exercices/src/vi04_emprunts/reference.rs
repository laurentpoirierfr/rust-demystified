//! VI.4.2 : rendre une référence, modifier en place.

/// Une ligne du panier, avec son prix unitaire.
#[derive(Debug, PartialEq)]
pub struct Ligne {
    pub reference: &'static str,
    pub prix_centimes: u32,
    pub quantite: u32,
}

/// La ligne qui coûte le plus cher au total, sans rien copier.
pub fn plus_chere(lignes: &[Ligne]) -> Option<&Ligne> {
    lignes.iter().max_by_key(|l| l.prix_centimes * l.quantite)
}

/// Augmente tous les prix de `pourcent`, en place.
pub fn augmenter(lignes: &mut [Ligne], pourcent: u32) {
    for ligne in lignes.iter_mut() {
        ligne.prix_centimes += ligne.prix_centimes * pourcent / 100;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panier() -> Vec<Ligne> {
        vec![
            Ligne {
                reference: "CAF-0042",
                prix_centimes: 3490,
                quantite: 1,
            },
            Ligne {
                reference: "THE-0031",
                prix_centimes: 890,
                quantite: 5,
            },
        ]
    }

    #[test]
    fn la_plus_chere_est_une_reference_dans_le_panier() {
        let lignes = panier();
        let ligne = plus_chere(&lignes).expect("panier non vide");
        assert_eq!(ligne.reference, "THE-0031");
        assert!(std::ptr::eq(ligne, &lignes[1]));
        assert_eq!(plus_chere(&[]), None);
    }

    #[test]
    fn augmenter_en_place() {
        let mut lignes = panier();
        augmenter(&mut lignes, 10);
        assert_eq!(lignes[0].prix_centimes, 3839);
        assert_eq!(lignes[1].prix_centimes, 979);
    }
}
