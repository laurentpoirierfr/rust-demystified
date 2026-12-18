//! Répartir un calcul inégal : des tranches fixes contre le vol de travail de rayon.

use concurrence_pratique::{cout, travail};
use rayon::prelude::*;
use std::thread;
use std::time::{Duration, Instant};

const PRODUITS: usize = 2_000;
const THREADS: usize = 16;

fn ms(d: Duration) -> String {
    format!("{:7.1} ms", d.as_secs_f64() * 1000.0)
}

fn sequentiel() -> u64 {
    (0..PRODUITS)
        .map(|i| travail(i as u64, cout(i)))
        .fold(0, |a, b| a ^ b)
}

/// 16 tranches de 125 produits, une par thread.
fn tranches() -> (u64, Vec<Duration>) {
    let taille = PRODUITS.div_ceil(THREADS);
    let indices: Vec<usize> = (0..PRODUITS).collect();
    thread::scope(|s| {
        let poignees: Vec<_> = indices
            .chunks(taille)
            .map(|tranche| {
                s.spawn(move || {
                    let debut = Instant::now();
                    let r = tranche
                        .iter()
                        .map(|&i| travail(i as u64, cout(i)))
                        .fold(0, |a, b| a ^ b);
                    (r, debut.elapsed())
                })
            })
            .collect();
        let mut r = 0;
        let mut durees = Vec::new();
        for p in poignees {
            let (x, d) = p.join().unwrap();
            r ^= x;
            durees.push(d);
        }
        (r, durees)
    })
}

fn avec_rayon() -> u64 {
    (0..PRODUITS)
        .into_par_iter()
        .map(|i| travail(i as u64, cout(i)))
        .reduce(|| 0, |a, b| a ^ b)
}

/// Des morceaux d'un seul produit : rayon peut tout répartir.
fn avec_rayon_fin() -> u64 {
    (0..PRODUITS)
        .into_par_iter()
        .with_max_len(1)
        .map(|i| travail(i as u64, cout(i)))
        .reduce(|| 0, |a, b| a ^ b)
}

/// Le témoin : `PRODUITS` calculs de même coût.
fn uniforme(tours: u64) -> u64 {
    (0..PRODUITS)
        .into_par_iter()
        .map(|i| travail(i as u64, tours))
        .reduce(|| 0, |a, b| a ^ b)
}

fn main() {
    let total: u64 = (0..PRODUITS).map(cout).sum();
    println!(
        "-- {PRODUITS} produits, {:.0} millions de tours ; le premier en demande {:.1} %, les 125 premiers {:.1} %",
        total as f64 / 1e6,
        cout(0) as f64 * 100.0 / total as f64,
        (0..125).map(cout).sum::<u64>() as f64 * 100.0 / total as f64
    );
    println!(
        "   machine : {} threads matériels",
        thread::available_parallelism().unwrap()
    );

    let debut = Instant::now();
    let attendu = sequentiel();
    let t_seq = debut.elapsed();
    let gain = |t: Duration| {
        format!(
            "{}  (× {:.1})",
            ms(t),
            t_seq.as_secs_f64() / t.as_secs_f64()
        )
    };
    println!("-- séquentiel                    {}", ms(t_seq));
    let debut = Instant::now();
    travail(0, cout(0));
    println!(
        "   le premier produit seul       {}  ← borne : aucun découpage ne fait mieux",
        ms(debut.elapsed())
    );

    let debut = Instant::now();
    let (r, durees) = tranches();
    let t = debut.elapsed();
    assert_eq!(r, attendu);
    println!("-- 16 tranches fixes             {}", gain(t));
    println!(
        "   tranche 1 : {} ; tranche 2 : {} ; tranche 16 : {}",
        ms(durees[0]),
        ms(durees[1]),
        ms(durees[15])
    );

    let debut = Instant::now();
    assert_eq!(avec_rayon(), attendu);
    println!("-- rayon, par_iter               {}", gain(debut.elapsed()));

    let debut = Instant::now();
    assert_eq!(avec_rayon_fin(), attendu);
    println!("-- rayon, with_max_len(1)        {}", gain(debut.elapsed()));

    let debut = Instant::now();
    let r_seq = (0..PRODUITS)
        .map(|i| travail(i as u64, total / PRODUITS as u64))
        .fold(0, |a, b| a ^ b);
    let t_u = debut.elapsed();
    let debut = Instant::now();
    assert_eq!(uniforme(total / PRODUITS as u64), r_seq);
    let t = debut.elapsed();
    println!(
        "-- témoin : même travail, réparti également : séquentiel {}, par_iter {}  (× {:.1})",
        ms(t_u),
        ms(t),
        t_u.as_secs_f64() / t.as_secs_f64()
    );

    println!("-- with_max_len(1) selon le nombre de threads");
    for n in [1, 2, 4, 8, 12, 16] {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(n)
            .build()
            .unwrap();
        let debut = Instant::now();
        assert_eq!(pool.install(avec_rayon_fin), attendu);
        println!("   {n:>2} threads  {}", gain(debut.elapsed()));
    }
}
