//! Des références qui empruntent aux commandes et au catalogue.

use durees::{Commande, Etiquette, Ligne, plus_chere, premier_produit};

/// Le catalogue : des littéraux, qui vivent aussi longtemps que le programme.
const PRODUITS: [&str; 3] = ["Moulin", "Filtre", "Tasse"];

fn ligne(produit: &str, quantite: u32, centimes: u32) -> Ligne {
    Ligne {
        produit: produit.to_string(),
        quantite,
        centimes,
    }
}

fn main() {
    let lundi = Commande {
        numero: 1042,
        lignes: vec![ligne("Moulin", 1, 3490), ligne("Filtre", 10, 20)],
    };
    let mardi = Commande {
        numero: 1043,
        lignes: vec![ligne("Café en grains", 4, 1010)],
    };

    let chere = plus_chere(&lundi, &mardi);
    println!(
        "-- plus chère de {} et {} : {:?}",
        lundi.numero,
        mardi.numero,
        chere.map(|l| &l.produit)
    );
    println!(
        "-- premier produit de {} : {:?}",
        lundi.numero,
        premier_produit(&lundi)
    );

    // Une étiquette qui emprunte au catalogue : 'static, elle peut vivre partout.
    let vitrine: Etiquette<'static> = Etiquette {
        produit: PRODUITS[0],
        centimes: 3490,
    };
    // Une étiquette qui emprunte à la commande : elle ne lui survivra pas.
    let recu = Etiquette {
        produit: &mardi.lignes[0].produit,
        centimes: mardi.lignes[0].montant(),
    };
    println!("-- {vitrine:?}");
    println!("-- {recu:?}");
}
