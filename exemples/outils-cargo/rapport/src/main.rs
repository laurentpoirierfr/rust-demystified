//! `rapport` : le chiffre d'affaires de N commandes simulées, par catégorie.
//!
//!     rapport [nombre de commandes] [--json]

use noyau::{Hasard, Rapport, commande};
use std::env;
use std::time::Instant;

fn main() {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let nombre: u64 = arguments
        .iter()
        .find_map(|a| a.parse().ok())
        .unwrap_or(2_000_000);
    let json = arguments.iter().any(|a| a == "--json");

    let debut = Instant::now();
    let mut hasard = Hasard::new(42);
    let mut rapport = Rapport::default();
    for _ in 0..nombre {
        rapport.ajoute(&commande(&mut hasard));
    }
    let duree = debut.elapsed();

    if json {
        afficher_json(&rapport);
    } else {
        println!("{} commandes", rapport.commandes);
        for (categorie, montant) in &rapport.par_categorie {
            println!("  {categorie:<12} {montant:>14} €");
        }
        println!("  {:<12} {:>14} €", "total", rapport.total());
    }
    eprintln!("calcul : {:.2} s", duree.as_secs_f64());
}

#[cfg(feature = "json")]
fn afficher_json(rapport: &Rapport) {
    println!("{}", rapport.en_json());
}

#[cfg(not(feature = "json"))]
fn afficher_json(_: &Rapport) {
    eprintln!("rapport a été compilé sans la fonctionnalité « json »");
    std::process::exit(2);
}
