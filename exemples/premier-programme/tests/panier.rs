//! Test d'intégration : le programme vu de l'extérieur, par son API publique.

use panier::{lire_ligne, total};

#[test]
fn total_du_panier() {
    let lignes = [
        lire_ligne("Café en grains:3:10.10").unwrap(),
        lire_ligne("Filtre:1:0.20").unwrap(),
    ];
    assert_eq!(total(&lignes).to_string(), "30.50");
}
