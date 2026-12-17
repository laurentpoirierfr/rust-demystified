//! La version acceptée de refus/iteration.rs : calculer d'abord les lignes
//! offertes, en lisant le panier, puis les ajouter, en le modifiant.

use emprunts::Ligne;

fn main() {
    let mut lignes = vec![
        Ligne {
            produit: "Café en grains".to_string(),
            quantite: 3,
            centimes: 1010,
        },
        Ligne {
            produit: "Moulin".to_string(),
            quantite: 1,
            centimes: 3490,
        },
    ];
    let offerts: Vec<Ligne> = lignes
        .iter()
        .filter(|l| l.produit == "Café en grains")
        .map(|l| Ligne {
            produit: "Filtre offert".to_string(),
            quantite: l.quantite,
            centimes: 0,
        })
        .collect(); // fin de l'emprunt partagé
    lignes.extend(offerts); // emprunt exclusif
    for l in &lignes {
        println!("   {} × {}", l.quantite, l.produit);
    }
}
