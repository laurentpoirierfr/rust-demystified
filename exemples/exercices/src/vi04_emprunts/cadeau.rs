//! VI.4.1 : ajouter un cadeau au panier, après l'avoir parcouru.

/// Une ligne du panier.
#[derive(Clone, Debug, PartialEq)]
pub struct Ligne {
    pub reference: String,
    pub quantite: u32,
}

/// Ajoute une ligne « CAD-0001 » si une ligne compte au moins 10 articles,
/// une seule fois, même si plusieurs lignes y donnent droit.
pub fn ajouter_cadeau(panier: &mut Vec<Ligne>) {
    let droit = panier.iter().any(|l| l.quantite >= 10);
    if droit {
        panier.push(Ligne {
            reference: "CAD-0001".into(),
            quantite: 1,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ligne(reference: &str, quantite: u32) -> Ligne {
        Ligne {
            reference: reference.into(),
            quantite,
        }
    }

    #[test]
    fn un_seul_cadeau() {
        let mut panier = vec![ligne("CAF-0042", 10), ligne("THE-0007", 12)];
        ajouter_cadeau(&mut panier);
        assert_eq!(panier.len(), 3);
        assert_eq!(panier[2], ligne("CAD-0001", 1));
    }

    #[test]
    fn pas_de_cadeau_sous_dix() {
        let mut panier = vec![ligne("CAF-0042", 9)];
        ajouter_cadeau(&mut panier);
        assert_eq!(panier.len(), 1);
    }
}
