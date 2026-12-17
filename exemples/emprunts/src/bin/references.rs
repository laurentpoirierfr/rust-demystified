//! Lire et modifier le panier sans le prendre.

use emprunts::{Panier, ajouter, nombre_articles, plus_chere, total};
use std::mem::size_of;

fn main() {
    let mut panier = Panier::default();
    ajouter(&mut panier, "Café en grains", 3, 1010);
    ajouter(&mut panier, "Moulin", 1, 3490);

    // Deux lectures en même temps : autant d'emprunts partagés qu'on veut.
    let lecteur_1 = &panier;
    let lecteur_2 = &panier;
    println!("-- deux emprunts partagés");
    println!(
        "   total {} centimes, {} articles",
        total(lecteur_1),
        nombre_articles(lecteur_2)
    );

    // Une modification : un emprunt exclusif, puis le panier est toujours là.
    ajouter(&mut panier, "Filtre", 1, 20);
    println!("-- après ajouter(&mut panier, …)");
    println!(
        "   total {} centimes, {} articles",
        total(&panier),
        nombre_articles(&panier)
    );

    if let Some(ligne) = plus_chere(&panier) {
        println!(
            "-- ligne la plus chère : {} × {}",
            ligne.quantite, ligne.produit
        );
    }

    println!(
        "-- taille d'une référence : &Panier {} octets, &u32 {} octets, &str {} octets",
        size_of::<&Panier>(),
        size_of::<&u32>(),
        size_of::<&str>()
    );
}
