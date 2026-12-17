// Refusé : prix_achat est pub(crate) dans boutique-noyau ; une autre crate
// ne le voit pas.
use noyau::prelude::*;

fn main() {
    let moulin = Produit::new("REF-1", "Moulin", Centimes(3490));
    println!("{:?}", moulin.prix_achat);
}
