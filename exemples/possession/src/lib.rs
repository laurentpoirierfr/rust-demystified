//! Chapitre II.3 : le panier, la commande et la réservation de stock.

/// Une ligne du panier.
#[derive(Debug, Clone)]
pub struct Ligne {
    pub produit: String,
    pub quantite: u32,
    pub centimes: u32,
}

/// Le panier du client : un vecteur de lignes, alloué sur le tas.
#[derive(Debug, Clone, Default)]
pub struct Panier {
    pub lignes: Vec<Ligne>,
}

impl Panier {
    pub fn ajouter(&mut self, produit: &str, quantite: u32, centimes: u32) {
        self.lignes.push(Ligne {
            produit: produit.to_string(),
            quantite,
            centimes,
        });
    }

    pub fn total(&self) -> u32 {
        self.lignes.iter().map(|l| l.quantite * l.centimes).sum()
    }
}

/// Une commande validée : elle reprend les lignes du panier.
#[derive(Debug)]
pub struct Commande {
    pub numero: u32,
    pub lignes: Vec<Ligne>,
}

impl Commande {
    /// Transforme le panier en commande. Le panier est **pris** (déplacé) :
    /// après l'appel, l'appelant ne l'a plus.
    pub fn depuis(numero: u32, panier: Panier) -> Commande {
        Commande {
            numero,
            lignes: panier.lignes,
        }
    }
}

/// Une réservation de stock : tant qu'elle existe, les produits sont mis de
/// côté pour le client. Elle se libère d'elle-même à sa destruction.
pub struct Reservation {
    pub produit: String,
    pub quantite: u32,
}

impl Reservation {
    pub fn new(produit: &str, quantite: u32) -> Reservation {
        println!("   + réserve {quantite} × {produit}");
        Reservation {
            produit: produit.to_string(),
            quantite,
        }
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        println!("   - libère  {} × {}", self.quantite, self.produit);
    }
}
