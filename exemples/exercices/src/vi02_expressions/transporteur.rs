//! VI.2.2 : choisir le transporteur d'un colis.

/// Le transporteur selon le poids en grammes et la fragilité.
pub fn transporteur(poids_grammes: u32, fragile: bool) -> &'static str {
    match (poids_grammes, fragile) {
        (p, true) if p > 20_000 => "transporteur spécial",
        (_, true) => "colis protégé",
        (0..=500, false) => "lettre suivie",
        (501..=30_000, false) => "colis",
        (_, false) => "transporteur spécial",
    }
}

#[cfg(test)]
mod tests {
    use super::transporteur;

    #[test]
    fn selon_le_poids() {
        assert_eq!(transporteur(500, false), "lettre suivie");
        assert_eq!(transporteur(501, false), "colis");
        assert_eq!(transporteur(30_000, false), "colis");
        assert_eq!(transporteur(30_001, false), "transporteur spécial");
    }

    #[test]
    fn le_fragile_d_abord() {
        assert_eq!(transporteur(200, true), "colis protégé");
        assert_eq!(transporteur(20_000, true), "colis protégé");
        assert_eq!(transporteur(20_001, true), "transporteur spécial");
    }
}
