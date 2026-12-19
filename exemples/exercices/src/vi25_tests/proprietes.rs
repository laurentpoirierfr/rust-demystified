//! VI.25.2 : répartir une remise sur les lignes, et ses propriétés.

/// Répartit `remise` centimes sur les lignes, au prorata de leur montant.
/// Les centimes restants après l'arrondi vont aux premières lignes, si bien que
/// la somme est exacte.
pub fn repartir(remise: u64, lignes: &[u64]) -> Vec<u64> {
    let total: u64 = lignes.iter().sum();
    if total == 0 {
        return vec![0; lignes.len()];
    }
    let remise = remise.min(total);
    // u128 : `remise * ligne` peut dépasser u64 pour de grands montants.
    let mut parts: Vec<u64> = lignes
        .iter()
        .map(|&l| (remise as u128 * l as u128 / total as u128) as u64)
        .collect();
    let mut reste = remise - parts.iter().sum::<u64>();
    for (part, &ligne) in parts.iter_mut().zip(lignes) {
        if reste == 0 {
            break;
        }
        if *part < ligne {
            *part += 1;
            reste -= 1;
        }
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::repartir;
    use proptest::prelude::*;

    #[test]
    fn un_exemple() {
        assert_eq!(repartir(100, &[3490, 890, 4590]), [39, 10, 51]);
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(2000))]

        #[test]
        fn la_somme_est_exacte(lignes in prop::collection::vec(0u64..1_000_000, 0..20), remise in 0u64..5_000_000) {
            let parts = repartir(remise, &lignes);
            let total: u64 = lignes.iter().sum();
            prop_assert_eq!(parts.len(), lignes.len());
            prop_assert_eq!(parts.iter().sum::<u64>(), remise.min(total));
        }

        #[test]
        fn aucune_ligne_negative(lignes in prop::collection::vec(0u64..1_000_000, 1..20), remise in 0u64..5_000_000) {
            for (part, ligne) in repartir(remise, &lignes).iter().zip(&lignes) {
                prop_assert!(part <= ligne);
            }
        }

        #[test]
        fn valeurs_extremes(ligne in (u64::MAX / 4)..(u64::MAX / 2)) {
            prop_assert_eq!(repartir(u64::MAX, &[ligne, ligne]).iter().sum::<u64>(), 2 * ligne);
        }
    }
}
