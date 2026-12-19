//! VI.13.1 : additionner les ventes en parallèle, sur des emprunts.

use std::thread;

/// Le total des ventes, réparti sur `fils` fils d'exécution.
pub fn total_parallele(ventes: &[u64], fils: usize) -> u64 {
    let taille = ventes.len().div_ceil(fils.max(1)).max(1);
    thread::scope(|s| {
        let taches: Vec<_> = ventes
            .chunks(taille)
            .map(|morceau| s.spawn(move || morceau.iter().sum::<u64>()))
            .collect();
        taches
            .into_iter()
            .map(|t| t.join().expect("un fil a paniqué"))
            .sum()
    })
}

#[cfg(test)]
mod tests {
    use super::total_parallele;

    #[test]
    fn meme_total_que_sequentiel() {
        let ventes: Vec<u64> = (1..=10_000).collect();
        let attendu: u64 = ventes.iter().sum();
        for fils in [1, 3, 8, 20_000] {
            assert_eq!(total_parallele(&ventes, fils), attendu);
        }
        assert_eq!(total_parallele(&[], 4), 0);
    }
}
