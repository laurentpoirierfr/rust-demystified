//! VI.26.3 : des commandes de test reproductibles, totalisées en parallèle.

use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use rayon::prelude::*;

/// `n` commandes de test, chacune une liste de (prix, quantité). La même
/// graine donne toujours les mêmes commandes.
pub fn commandes_de_test(n: usize, graine: u64) -> Vec<Vec<(u64, u32)>> {
    let mut rng = StdRng::seed_from_u64(graine);
    (0..n)
        .map(|_| {
            let lignes = rng.random_range(1..=5);
            (0..lignes)
                .map(|_| (rng.random_range(100..=50_000), rng.random_range(1..=3)))
                .collect()
        })
        .collect()
}

fn total(commande: &[(u64, u32)]) -> u64 {
    commande.iter().map(|&(p, q)| p * q as u64).sum()
}

/// Le chiffre d'affaires, calculé sur tous les cœurs.
pub fn chiffre_affaires(commandes: &[Vec<(u64, u32)>]) -> u64 {
    commandes.par_iter().map(|c| total(c)).sum()
}

/// La commande la plus chère, en parallèle ; la première en cas d'égalité.
pub fn plus_grosse(commandes: &[Vec<(u64, u32)>]) -> Option<(usize, u64)> {
    commandes
        .par_iter()
        .enumerate()
        .map(|(i, c)| (i, total(c)))
        .max_by_key(|&(i, t)| (t, std::cmp::Reverse(i)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reproductible() {
        assert_eq!(commandes_de_test(1000, 42), commandes_de_test(1000, 42));
        assert_ne!(commandes_de_test(1000, 42), commandes_de_test(1000, 43));
    }

    #[test]
    fn meme_resultat_qu_en_sequence() {
        let commandes = commandes_de_test(100_000, 7);
        let sequentiel: u64 = commandes.iter().map(|c| total(c)).sum();
        assert_eq!(chiffre_affaires(&commandes), sequentiel);
        let (i, t) = plus_grosse(&commandes).unwrap();
        assert_eq!(t, commandes.iter().map(|c| total(c)).max().unwrap());
        assert_eq!(i, commandes.iter().position(|c| total(c) == t).unwrap());
    }
}
