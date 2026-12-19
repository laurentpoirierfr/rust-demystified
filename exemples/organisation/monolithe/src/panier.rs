//! Le panier et ses règles de remise.

use crate::catalogue::Produit;

/// Une ligne du panier : un produit, une quantité.
#[derive(Clone, Debug)]
pub struct Ligne {
    /// Le produit.
    pub produit: Produit,
    /// Le nombre d'articles.
    pub quantite: u32,
}

/// Un panier : des lignes, et un total calculé.
#[derive(Clone, Debug, Default)]
pub struct Panier {
    lignes: Vec<Ligne>,
}

impl Panier {
    /// Ajoute des articles ; une même référence ne fait qu'une ligne.
    pub fn ajouter(&mut self, produit: Produit, quantite: u32) {
        match self
            .lignes
            .iter_mut()
            .find(|l| l.produit.reference == produit.reference)
        {
            Some(ligne) => ligne.quantite += quantite,
            None => self.lignes.push(Ligne { produit, quantite }),
        }
    }

    /// Le total, remise comprise : 10 % à partir de 10 articles d'une ligne.
    pub fn total_centimes(&self) -> u64 {
        self.lignes
            .iter()
            .map(|l| prix_ligne(l.produit.prix_centimes, l.quantite))
            .sum()
    }
}

fn prix_ligne(prix: u64, quantite: u32) -> u64 {
    let brut = prix * quantite as u64;
    if quantite >= 10 {
        brut - brut / 10
    } else {
        brut
    }
}

#[cfg(test)]
mod tests {
    use super::prix_ligne;

    #[test]
    fn remise_a_partir_de_dix() {
        assert_eq!(prix_ligne(1000, 9), 9000);
        assert_eq!(prix_ligne(1000, 10), 9000);
    }
}
