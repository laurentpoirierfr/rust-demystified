//! Les macros de la boutique à l'œuvre.

use macros::{Fiche, catalogue, compte, plus_port};

#[derive(Fiche)]
#[allow(dead_code)] // carte n'est jamais lue : la fiche la masque
struct Client {
    nom: String,
    ville: String,
    #[fiche(masque)]
    carte: String,
    commandes: u32,
}

fn main() {
    let produits = catalogue! {
        "REF-1" => "Moulin", 34,90;
        "REF-2" => "Filtre", 0,20;
        "REF-3" => "Théière", 24,50;
    };
    println!("-- catalogue! : {} produits", produits.len());
    for p in &produits {
        println!("   {} {:<8} {:>5} centimes", p.reference, p.nom, p.centimes);
    }
    println!("-- compte!(a b c d) = {}", compte!(a b c d));
    let total = 10;
    println!(
        "-- plus_port!(total * 2) = {} : le total de l'appelant ({total}), pas celui de la macro",
        plus_port!(total * 2)
    );

    let alice = Client {
        nom: "Alice".into(),
        ville: "Lyon".into(),
        carte: "4970 1234 5678 9012".into(),
        commandes: 7,
    };
    println!("-- #[derive(Fiche)] :\n{}", alice.fiche());
}
