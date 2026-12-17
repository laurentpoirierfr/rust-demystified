//! Des propriétés du total, vérifiées sur des paniers tirés au hasard.

use proptest::prelude::*;
use proptest::test_runner::{FileFailurePersistence, RngSeed};
use tests_boutique::{ErreurTotal, Ligne, total, total_naif};

/// Des paniers plausibles : jusqu'à 10 lignes, des prix jusqu'à 100 000 €,
/// et une quantité choisie par le client, donc quelconque.
fn panier() -> impl Strategy<Value = Vec<Ligne>> {
    let ligne = (0..=10_000_000_u64, any::<u32>()).prop_map(|(prix_centimes, quantite)| Ligne {
        prix_centimes,
        quantite,
    });
    proptest::collection::vec(ligne, 0..=10)
}

/// Les mêmes, avec les valeurs extrêmes qu'un client malveillant choisirait.
fn panier_extremes() -> impl Strategy<Value = Vec<Ligne>> {
    let prix = prop_oneof![0..=10_000_000_u64, Just(10_000_000)];
    let quantite = prop_oneof![any::<u32>(), Just(u32::MAX), Just(0)];
    let ligne = (prix, quantite).prop_map(|(prix_centimes, quantite)| Ligne {
        prix_centimes,
        quantite,
    });
    proptest::collection::vec(ligne, 0..=10)
}

/// Graine fixe, pour des résultats reproductibles ; pas de fichier de
/// régressions dans le dépôt.
fn reglages() -> ProptestConfig {
    ProptestConfig {
        rng_seed: RngSeed::Fixed(2026),
        failure_persistence: Some(Box::new(FileFailurePersistence::Off)),
        ..ProptestConfig::default()
    }
}

/// L'oracle : le même calcul en u128, lent mais évident.
fn oracle(lignes: &[Ligne], remise: u8) -> Option<u64> {
    let brut: u128 = lignes
        .iter()
        .map(|l| l.prix_centimes as u128 * l.quantite as u128)
        .sum();
    u64::try_from(brut).ok()?;
    Some((brut * (100 - remise as u128) / 100) as u64)
}

proptest! {
    #![proptest_config(reglages())]

    #[test]
    #[ignore = "montre l'échec de la version naïve"]
    fn naif_ne_panique_jamais(lignes in panier(), remise in any::<u8>()) {
        let _ = total_naif(&lignes, remise);
    }

    #[test]
    #[ignore = "montre l'échec de la version naïve"]
    fn naif_egal_a_l_oracle(lignes in panier(), remise in 0..=100_u8) {
        prop_assert_eq!(Some(total_naif(&lignes, remise)), oracle(&lignes, remise));
    }

    #[test]
    #[ignore = "montre l'échec de la version naïve"]
    fn naif_egal_a_l_oracle_extremes(lignes in panier_extremes(), remise in 0..=100_u8) {
        prop_assert_eq!(Some(total_naif(&lignes, remise)), oracle(&lignes, remise));
    }

    #[test]
    fn egal_a_l_oracle(lignes in panier_extremes(), remise in 0..=100_u8) {
        match oracle(&lignes, remise) {
            Some(attendu) => prop_assert_eq!(total(&lignes, remise), Ok(attendu)),
            None => prop_assert_eq!(total(&lignes, remise), Err(ErreurTotal::Debordement)),
        }
    }

    #[test]
    fn une_remise_ne_fait_jamais_payer_plus(lignes in panier_extremes(), remise in 0..=100_u8) {
        if let (Ok(avec), Ok(sans)) = (total(&lignes, remise), total(&lignes, 0)) {
            prop_assert!(avec <= sans);
        }
    }

    #[test]
    fn remise_invalide_refusee(lignes in panier(), remise in 101..=255_u8) {
        prop_assert_eq!(total(&lignes, remise), Err(ErreurTotal::RemiseInvalide(remise)));
    }
}
