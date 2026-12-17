//! Chapitre III.9 : tour d'horizon de quelques crates.

use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

/// Une commande simulée : des lignes (prix en centimes, quantité).
pub struct Commande {
    pub lignes: Vec<(u64, u32)>,
}

impl Commande {
    pub fn total(&self) -> u64 {
        self.lignes.iter().map(|&(p, q)| p * q as u64).sum()
    }
}

/// `n` commandes tirées au hasard, toujours les mêmes pour une même graine.
pub fn commandes(n: usize, graine: u64) -> Vec<Commande> {
    let mut rng = StdRng::seed_from_u64(graine);
    (0..n)
        .map(|_| {
            let nb = rng.random_range(1..=5);
            Commande {
                lignes: (0..nb)
                    .map(|_| (rng.random_range(10..=50_000), rng.random_range(1..=3)))
                    .collect(),
            }
        })
        .collect()
}
