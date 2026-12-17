//! Les traits de la bibliothèque standard, sur une ligne de commande.

use std::collections::HashSet;
use std::fmt;
use traits::Centimes;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Ligne {
    produit: String,
    quantite: u32,
    prix: Centimes,
}

impl fmt::Display for Ligne {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} × {} à {}", self.quantite, self.produit, self.prix)
    }
}

/// Les réglages de la boutique : Default donne des valeurs de départ.
#[derive(Debug, Default)]
struct Reglages {
    frais_de_port: Centimes,
    livraison_offerte: bool,
    message: String,
}

impl From<(&str, u32, u32)> for Ligne {
    fn from((produit, quantite, centimes): (&str, u32, u32)) -> Ligne {
        Ligne {
            produit: produit.to_string(),
            quantite,
            prix: Centimes(centimes),
        }
    }
}

fn main() {
    let moulin = Ligne::from(("Moulin", 1, 3490));
    let filtres: Ligne = ("Filtre", 10, 20).into();
    println!("-- Display : {moulin}");
    println!("-- Debug   : {filtres:?}");
    println!(
        "-- PartialEq : moulin == moulin.clone() → {}",
        moulin == moulin.clone()
    );

    let mut lignes = [
        moulin.clone(),
        filtres.clone(),
        Ligne::from(("Café", 3, 1010)),
    ];
    lignes.sort(); // Ord dérivé : par produit, puis quantité, puis prix
    println!(
        "-- Ord : {:?}",
        lignes
            .iter()
            .map(|l| l.produit.as_str())
            .collect::<Vec<_>>()
    );
    lignes.sort_by_key(|l| std::cmp::Reverse(l.prix));
    println!(
        "-- par prix décroissant : {:?}",
        lignes
            .iter()
            .map(|l| l.produit.as_str())
            .collect::<Vec<_>>()
    );

    let uniques: HashSet<Ligne> = [moulin.clone(), moulin, filtres].into_iter().collect();
    println!("-- Hash + Eq : {} lignes distinctes sur 3", uniques.len());

    let reglages = Reglages {
        message: "Bienvenue".into(),
        ..Default::default()
    };
    println!("-- Default : {reglages:?}");
    println!(
        "   port {}, offerte {}, message « {} »",
        reglages.frais_de_port, reglages.livraison_offerte, reglages.message
    );
}
