//! Le total vérifié coûte-t-il plus cher que la version naïve ?

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use tests_boutique::{Ligne, total, total_naif};

fn bancs(c: &mut Criterion) {
    for n in [10, 1000] {
        let panier: Vec<Ligne> = (0..n)
            .map(|i| Ligne {
                prix_centimes: 100 + i as u64 * 7,
                quantite: 1 + i % 5,
            })
            .collect();
        c.bench_function(&format!("naif/{n}"), |b| {
            b.iter(|| total_naif(black_box(&panier), black_box(10)))
        });
        c.bench_function(&format!("verifie/{n}"), |b| {
            b.iter(|| total(black_box(&panier), black_box(10)))
        });
    }
}

criterion_group!(benches, bancs);
criterion_main!(benches);
