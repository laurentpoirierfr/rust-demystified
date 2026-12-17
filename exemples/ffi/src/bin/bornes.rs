//! get_unchecked contre l'indexation vérifiée : 10 millions de lectures à
//! des positions aléatoires.

use ffi::sur::{separer_mut, somme_indexee, somme_indexee_sans_verification};
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let mut prix = [3490, 790, 2450, 20];
    let (a, b) = separer_mut(&mut prix, 2);
    a[0] -= 100;
    b[1] += 5;
    println!("-- separer_mut : {prix:?}");

    let montants: Vec<u32> = (0..1_000_000u32).map(|i| i % 9973).collect();
    let mut x: u64 = 1;
    let positions: Vec<usize> = (0..10_000_000)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x % montants.len() as u64) as usize
        })
        .collect();
    let mesure = |nom: &str, f: &dyn Fn() -> u64| {
        let mut meilleur = f64::MAX;
        let mut total = 0;
        for _ in 0..5 {
            let debut = Instant::now();
            total = black_box(f());
            meilleur = meilleur.min(debut.elapsed().as_secs_f64());
        }
        println!("   {nom:<26} total {total} · {:>5.1} ms", meilleur * 1e3);
    };
    println!("-- 10 000 000 de lectures à des positions aléatoires");
    mesure("montants[i]", &|| {
        somme_indexee(black_box(&montants), &positions)
    });
    // SAFETY : toutes les positions sont < montants.len() (modulo ci-dessus).
    mesure("get_unchecked(i)", &|| unsafe {
        somme_indexee_sans_verification(black_box(&montants), &positions)
    });
}
