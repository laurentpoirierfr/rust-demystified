//! Le déplacement : le panier devient une commande, sans recopier ses lignes.

use possession::{Commande, Panier};
use std::mem::size_of;

fn main() {
    let mut panier = Panier::default();
    panier.ajouter("Café en grains", 3, 1010);
    panier.ajouter("Filtre", 1, 20);

    println!(
        "-- taille sur la pile : Panier {} octets, String {} octets",
        size_of::<Panier>(),
        size_of::<String>()
    );
    let tas_avant = panier.lignes.as_ptr();
    println!("   total du panier : {} centimes", panier.total());

    let commande = Commande::depuis(1042, panier);
    let tas_apres = commande.lignes.as_ptr();
    println!("-- après Commande::depuis(1042, panier)");
    println!(
        "   commande {} : {} lignes",
        commande.numero,
        commande.lignes.len()
    );
    println!(
        "   lignes au même endroit du tas : {}",
        tas_avant == tas_apres
    );

    let nom = String::from("Moulin");
    let autre = nom; // déplacement : `nom` n'est plus utilisable
    println!("-- let autre = nom; → autre = {autre}");
}
