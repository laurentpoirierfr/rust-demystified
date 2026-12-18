//! Les deux versions de la recherche, sur 50 000 produits.

use criterion::{Criterion, criterion_group, criterion_main};
use profilage::{catalogue, rechercher, rechercher_naif};
use std::hint::black_box;

fn recherche(c: &mut Criterion) {
    let produits = catalogue(50_000);
    let mut groupe = c.benchmark_group("recherche café");
    groupe.bench_function("naif", |b| {
        b.iter(|| rechercher_naif(&produits, black_box("café")))
    });
    groupe.bench_function("rapide", |b| {
        b.iter(|| rechercher(&produits, black_box("café")))
    });
    groupe.finish();
}

criterion_group!(benches, recherche);
criterion_main!(benches);
