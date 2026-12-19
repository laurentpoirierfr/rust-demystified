//! VI.10.1 : le chiffre d'affaires d'une catégorie, en une chaîne d'adaptateurs.

/// Une ligne de vente.
pub struct Vente {
    pub categorie: &'static str,
    pub prix_centimes: u64,
    pub quantite: u32,
    pub remboursee: bool,
}

/// Le chiffre d'affaires d'une catégorie, hors ventes remboursées.
pub fn chiffre_affaires(ventes: &[Vente], categorie: &str) -> u64 {
    ventes
        .iter()
        .filter(|v| v.categorie == categorie && !v.remboursee)
        .map(|v| v.prix_centimes * v.quantite as u64)
        .sum()
}

/// Les trois plus grosses ventes d'une catégorie, en centimes, de la plus grosse
/// à la plus petite.
pub fn podium(ventes: &[Vente], categorie: &str) -> Vec<u64> {
    let mut totaux: Vec<u64> = ventes
        .iter()
        .filter(|v| v.categorie == categorie && !v.remboursee)
        .map(|v| v.prix_centimes * v.quantite as u64)
        .collect();
    totaux.sort_unstable_by(|a, b| b.cmp(a));
    totaux.truncate(3);
    totaux
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vente(
        categorie: &'static str,
        prix_centimes: u64,
        quantite: u32,
        remboursee: bool,
    ) -> Vente {
        Vente {
            categorie,
            prix_centimes,
            quantite,
            remboursee,
        }
    }

    fn ventes() -> Vec<Vente> {
        vec![
            vente("thé", 890, 5, false),
            vente("café", 3490, 1, false),
            vente("thé", 4590, 1, true),
            vente("thé", 1290, 2, false),
            vente("thé", 690, 1, false),
            vente("thé", 2990, 1, false),
        ]
    }

    #[test]
    fn hors_remboursements() {
        assert_eq!(chiffre_affaires(&ventes(), "thé"), 4450 + 2580 + 690 + 2990);
        assert_eq!(chiffre_affaires(&ventes(), "épices"), 0);
    }

    #[test]
    fn les_trois_premieres() {
        assert_eq!(podium(&ventes(), "thé"), [4450, 2990, 2580]);
    }
}
