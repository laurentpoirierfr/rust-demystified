// Refusé : une quantité n'est pas un montant.
use idiomatique::types::{Centimes, Quantite};

fn main() {
    let prix = Centimes::new(3490);
    let q = Quantite::from(2);
    let _ = prix + q;
}
