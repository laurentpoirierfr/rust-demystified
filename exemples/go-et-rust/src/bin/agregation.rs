//! Charge 5 millions de lignes de commande, puis calcule le chiffre
//! d'affaires de chaque produit et affiche les trois premiers.

use go_et_rust::Hasard;
use std::collections::HashMap;

const LIGNES: usize = 5_000_000;
const PRODUITS: u64 = 50_000;

struct Ligne {
    produit: String,
    quantite: u64,
    prix_centimes: u64,
}

fn main() {
    let mut h = Hasard::new(2026);
    let mut lignes = Vec::with_capacity(LIGNES);
    for _ in 0..LIGNES {
        lignes.push(Ligne {
            produit: format!("P{:05}", h.sous(PRODUITS)),
            quantite: 1 + h.sous(5),
            prix_centimes: 100 + h.sous(99_900),
        });
    }

    let mut ca: HashMap<&str, u64> = HashMap::new();
    for l in &lignes {
        *ca.entry(&l.produit).or_default() += l.quantite * l.prix_centimes;
    }

    let mut classement: Vec<(&str, u64)> = ca.into_iter().collect();
    classement.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("lignes : {}, produits : {}", lignes.len(), classement.len());
    for (produit, centimes) in &classement[..3] {
        println!("{produit} : {}.{:02} €", centimes / 100, centimes % 100);
    }
}
