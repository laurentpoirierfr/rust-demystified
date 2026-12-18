//! Chapitre V.2 : concurrence en pratique.

/// Un calcul qui ne se vectorise pas et que l'optimiseur ne peut pas
/// supprimer : `n` tours d'un mélange dépendant du tour précédent.
pub fn travail(graine: u64, n: u64) -> u64 {
    let mut x = graine | 1;
    for i in 0..n {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x = x.wrapping_add(i);
    }
    std::hint::black_box(x)
}

/// Le coût du produit de rang `i` du catalogue, trié par popularité : le
/// premier a beaucoup d'avis à analyser, le millième presque aucun (loi de Zipf).
pub fn cout(i: usize) -> u64 {
    40_000_000 / (i as u64 + 1) + 40_000
}
