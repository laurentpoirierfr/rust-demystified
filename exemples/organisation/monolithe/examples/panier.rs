//! Un exemple d'utilisation de la bibliothèque : cargo run --example panier

use boutique::{Panier, api::catalogue};

fn main() {
    let mut panier = Panier::default();
    for p in catalogue() {
        panier.ajouter(p, 10);
    }
    println!("total : {} centimes", panier.total_centimes());
}
