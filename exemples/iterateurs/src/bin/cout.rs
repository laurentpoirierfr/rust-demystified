//! Boucle ou itérateurs : 10 millions de ventes, 8 catégories, meilleur de
//! 5 passages.

use iterateurs::{ca_boucle, ca_iterateurs, ventes};
use std::hint::black_box;
use std::time::Instant;

fn mesure(nom: &str, calcul: impl Fn() -> u64) {
    let mut meilleur = f64::MAX;
    let mut total = 0;
    for _ in 0..5 {
        let debut = Instant::now();
        total = black_box(calcul());
        meilleur = meilleur.min(debut.elapsed().as_secs_f64());
    }
    println!("   {nom:<11} total {total} · {:>5.1} ms", meilleur * 1e3);
}

fn main() {
    let ventes = ventes(10_000_000);
    mesure("boucle", || {
        (0..8).map(|c| ca_boucle(black_box(&ventes), c)).sum()
    });
    mesure("itérateurs", || {
        (0..8).map(|c| ca_iterateurs(black_box(&ventes), c)).sum()
    });
}
