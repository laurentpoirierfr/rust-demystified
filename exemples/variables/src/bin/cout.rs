//! Le coût des contrôles de débordement : la somme de 100 millions de
//! quantités, avec l'opérateur `+` ordinaire. Compilé deux fois en release :
//! sans contrôle (par défaut), puis avec overflow-checks = true.

use std::hint::black_box;
use std::time::Instant;

fn main() {
    // Des quantités de 1 à 5, générées par xorshift avec une graine fixe.
    let mut x: u64 = 42;
    let quantites: Vec<u32> = (0..100_000_000)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x % 5) as u32 + 1
        })
        .collect();

    let mut meilleur = f64::MAX;
    let mut somme = 0;
    for _ in 0..5 {
        let debut = Instant::now();
        somme = total(black_box(&quantites));
        meilleur = meilleur.min(debut.elapsed().as_secs_f64());
    }
    println!(
        "somme {somme}, meilleur de 5 passages : {:.1} ms",
        meilleur * 1e3
    );
}

#[inline(never)]
fn total(quantites: &[u32]) -> u32 {
    let mut somme: u32 = 0;
    for &q in quantites {
        somme += q;
    }
    somme
}
