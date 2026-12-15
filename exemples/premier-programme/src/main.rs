//! `panier` : calcule le total d'un panier passé en arguments.
//!
//!     panier "Café en grains:3:10.10" "Filtre:1:0.20"

use panier::{lire_ligne, total};
use std::{env, process};

fn main() {
    let mut lignes = Vec::new();
    for argument in env::args().skip(1) {
        match lire_ligne(&argument) {
            Ok(ligne) => lignes.push(ligne),
            Err(erreur) => {
                eprintln!("ligne « {argument} » refusée : {erreur}");
                process::exit(2);
            }
        }
    }
    for l in &lignes {
        println!("{} × {} à {} €", l.quantite, l.produit, l.prix);
    }
    println!("total : {} €", total(&lignes));
}
