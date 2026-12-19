//! VI.12.1 : des règles de livraison gratuite qui se combinent.

/// Une règle, simple ou composée d'autres règles.
#[derive(Debug)]
pub enum Regle {
    MontantMin(u64),
    Categorie(&'static str),
    Et(Box<Regle>, Box<Regle>),
    Ou(Box<Regle>, Box<Regle>),
    Non(Box<Regle>),
}

/// Ce que la règle regarde dans le panier.
pub struct Panier {
    pub montant_centimes: u64,
    pub categories: Vec<&'static str>,
}

impl Regle {
    pub fn et(self, autre: Regle) -> Regle {
        Regle::Et(Box::new(self), Box::new(autre))
    }

    pub fn ou(self, autre: Regle) -> Regle {
        Regle::Ou(Box::new(self), Box::new(autre))
    }

    pub fn evaluer(&self, panier: &Panier) -> bool {
        match self {
            Regle::MontantMin(m) => panier.montant_centimes >= *m,
            Regle::Categorie(c) => panier.categories.contains(c),
            Regle::Et(a, b) => a.evaluer(panier) && b.evaluer(panier),
            Regle::Ou(a, b) => a.evaluer(panier) || b.evaluer(panier),
            Regle::Non(r) => !r.evaluer(panier),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_offert() {
        // Dès 50 €, ou dès 30 € pour le thé, sauf la vaisselle.
        let regle = Regle::MontantMin(5000)
            .ou(Regle::MontantMin(3000).et(Regle::Categorie("thé")))
            .et(Regle::Non(Box::new(Regle::Categorie("vaisselle"))));
        let panier = |montant_centimes, categories| Panier {
            montant_centimes,
            categories,
        };
        assert!(regle.evaluer(&panier(5200, vec!["café"])));
        assert!(regle.evaluer(&panier(3200, vec!["thé"])));
        assert!(!regle.evaluer(&panier(3200, vec!["café"])));
        assert!(!regle.evaluer(&panier(9000, vec!["thé", "vaisselle"])));
    }
}
