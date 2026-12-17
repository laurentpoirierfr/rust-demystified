//! Le dernier moulin : un en stock, deux commandes d'un moulin chacune.
//! Compilé en dev, le programme panique ; en release, le stock déborde.

use std::hint::black_box;
use variables::{retirer, retirer_verifie};

fn main() {
    let mut stock: u32 = black_box(1);
    for client in ["Alice", "Bruno"] {
        let quantite = black_box(1);
        // Le contrôle oublié : stock >= quantite.
        let stock_apres = retirer(stock, quantite);
        println!("{client} commande {quantite} moulin : stock {stock} → {stock_apres}");
        stock = stock_apres;
    }
    println!("version vérifiée : {:?}", retirer_verifie(0, 1));
}
