//! VI.3.2 : ce qui se copie, ce qui se clone.

/// Un montant : quatre octets, sans rien sur le tas. Le copier ne coûte rien.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Centimes(pub u32);

/// Une fiche produit : son nom est sur le tas. La dupliquer est explicite.
#[derive(Clone, Debug, PartialEq)]
pub struct Fiche {
    pub nom: String,
    pub prix: Centimes,
}

/// Une nouvelle fiche, au prix remisé ; l'originale ne change pas.
pub fn fiche_soldee(fiche: &Fiche, pourcent: u32) -> Fiche {
    let mut soldee = fiche.clone();
    soldee.prix = Centimes(fiche.prix.0 - fiche.prix.0 * pourcent / 100);
    soldee
}

#[cfg(test)]
mod tests {
    use super::*;

    fn est_copy<T: Copy>() {}

    #[test]
    fn centimes_se_copie() {
        est_copy::<Centimes>();
        let prix = Centimes(3490);
        let autre = prix; // une copie : `prix` reste utilisable
        assert_eq!(prix, autre);
    }

    #[test]
    fn la_fiche_originale_ne_change_pas() {
        let fiche = Fiche {
            nom: "Moulin à café".into(),
            prix: Centimes(3490),
        };
        let soldee = fiche_soldee(&fiche, 20);
        assert_eq!(soldee.prix, Centimes(2792));
        assert_eq!(fiche.prix, Centimes(3490));
        assert_eq!(soldee.nom, fiche.nom);
    }
}
