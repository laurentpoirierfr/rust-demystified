//! Des données reproductibles avec rand, et du calcul parallèle avec rayon.

use horizon::commandes;
use rayon::prelude::*;
use std::time::Instant;

fn ms(debut: Instant) -> f64 {
    debut.elapsed().as_secs_f64() * 1000.0
}

fn main() {
    let debut = Instant::now();
    let toutes = commandes(5_000_000, 2026);
    println!(
        "-- 5 000 000 commandes tirées avec la graine 2026 en {:.0} ms ; la première : {:?}",
        ms(debut),
        toutes[0].lignes
    );
    println!("   threads de rayon : {}", rayon::current_num_threads());

    let debut = Instant::now();
    let s: u64 = toutes.iter().map(|c| c.total()).sum();
    let t_seq = ms(debut);
    let debut = Instant::now();
    let p: u64 = toutes.par_iter().map(|c| c.total()).sum();
    let t_par = ms(debut);
    println!(
        "-- somme des totaux : {s} (séquentiel) = {p} (parallèle) : {}",
        s == p
    );
    println!(
        "   iter     {t_seq:>6.1} ms\n   par_iter {t_par:>6.1} ms  (× {:.1})",
        t_seq / t_par
    );

    let mut a: Vec<u64> = toutes.iter().map(|c| c.total()).collect();
    let mut b = a.clone();
    let debut = Instant::now();
    a.sort_unstable();
    let t_seq = ms(debut);
    let debut = Instant::now();
    b.par_sort_unstable();
    let t_par = ms(debut);
    println!("-- tri des 5 000 000 totaux");
    println!(
        "   sort_unstable     {t_seq:>6.1} ms\n   par_sort_unstable {t_par:>6.1} ms  (× {:.1})",
        t_seq / t_par
    );

    println!("-- 1 000 commandes seulement, 1 000 fois");
    let peu = &toutes[..1_000];
    let debut = Instant::now();
    for _ in 0..1_000 {
        std::hint::black_box(peu.iter().map(|c| c.total()).sum::<u64>());
    }
    let t_seq = ms(debut);
    let debut = Instant::now();
    for _ in 0..1_000 {
        std::hint::black_box(peu.par_iter().map(|c| c.total()).sum::<u64>());
    }
    let t_par = ms(debut);
    println!(
        "   iter     {t_seq:>6.1} ms\n   par_iter {t_par:>6.1} ms  (× {:.1})",
        t_seq / t_par
    );
}
