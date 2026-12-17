//! La caisse appelle la bibliothèque C, à travers l'API sûre.

use ffi::{facturer, mention, taux, total_tva, total_tva_rust};
use std::hint::black_box;
use std::time::Instant;

fn main() {
    for pays in ["FR", "DE", "CH", "XX", "F\0R"] {
        println!("-- {pays:?} : taux {:?}", taux(pays));
    }
    println!("-- facturer(\"FR\", 3490) = {:?}", facturer("FR", 3490));
    println!("-- mention(\"BE\") = {:?}", mention("BE"));

    // 10 000 mentions : chaque allocation C est rendue.
    let longueur: usize = (0..10_000).map(|_| mention("LU").unwrap().len()).sum();
    println!("-- 10000 mentions, {longueur} octets copiés");

    // Le coût d'un appel : 10 millions de montants, en un appel C ou en Rust ;
    // puis un appel C par montant.
    let montants: Vec<u32> = (0..10_000_000u32)
        .map(|i| i.wrapping_mul(2654435761) % 10_000)
        .collect();
    let mesure = |nom: &str, f: &dyn Fn() -> u64| {
        let mut meilleur = f64::MAX;
        let mut total = 0;
        for _ in 0..5 {
            let debut = Instant::now();
            total = black_box(f());
            meilleur = meilleur.min(debut.elapsed().as_secs_f64());
        }
        println!("   {nom:<34} total {total} · {:>5.1} ms", meilleur * 1e3);
    };
    println!("-- TVA de 10 000 000 de montants");
    mesure("un appel C pour tout", &|| {
        total_tva(black_box(&montants), 200)
    });
    mesure("en Rust", &|| total_tva_rust(black_box(&montants), 200));
    mesure("un appel C par montant", &|| {
        montants
            .iter()
            .map(|m| total_tva(std::slice::from_ref(m), 200))
            .sum()
    });
}
