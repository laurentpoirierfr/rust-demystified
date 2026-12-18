//! Chronomètre les deux versions, pour comparer les profils de compilation.

use profilage::{REQUETES, catalogue, rechercher, rechercher_naif};
use std::time::Instant;

fn main() {
    let profil = std::env::args().nth(1).unwrap_or_default();
    let produits = catalogue(50_000);
    let mut mesures = Vec::new();
    for (nom, n) in [("naif", 20), ("rapide", 200)] {
        let debut = Instant::now();
        for i in 0..n {
            let r = REQUETES[i % REQUETES.len()];
            let trouves = if nom == "naif" {
                rechercher_naif(&produits, r)
            } else {
                rechercher(&produits, r)
            };
            assert_eq!(trouves.len(), 10);
        }
        mesures.push(format!(
            "{nom} {:>6.1} ms",
            debut.elapsed().as_secs_f64() * 1000.0 / n as f64
        ));
    }
    let taille = std::fs::metadata(std::env::current_exe().unwrap())
        .unwrap()
        .len();
    println!(
        "   {profil:<10} {}   binaire {:>5.1} Mo",
        mesures.join("   "),
        taille as f64 / 1e6
    );
}
