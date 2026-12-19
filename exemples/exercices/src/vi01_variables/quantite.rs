//! VI.1.1 : la quantité venue de l'API de l'entrepôt.

use std::num::TryFromIntError;

/// Convertit la quantité reçue de l'entrepôt (un `i64` en JSON) en quantité
/// de la boutique (`u32`). Une valeur négative ou trop grande est refusée,
/// jamais tronquée.
pub fn quantite_boutique(recue: i64) -> Result<u32, TryFromIntError> {
    u32::try_from(recue)
}

#[cfg(test)]
mod tests {
    use super::quantite_boutique;

    #[test]
    fn une_quantite_ordinaire_passe() {
        assert_eq!(quantite_boutique(12), Ok(12));
        assert_eq!(quantite_boutique(0), Ok(0));
    }

    #[test]
    fn une_quantite_negative_est_refusee() {
        assert!(quantite_boutique(-1).is_err());
    }

    #[test]
    fn une_quantite_trop_grande_est_refusee() {
        // `as u32` donnerait 0 : 2^32 tronqué à ses 32 bits de poids faible.
        assert!(quantite_boutique(4_294_967_296).is_err());
        assert_eq!(quantite_boutique(4_294_967_295), Ok(u32::MAX));
    }
}
