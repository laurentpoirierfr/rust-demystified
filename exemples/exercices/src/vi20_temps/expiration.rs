//! VI.20.1 : le panier réservé quinze minutes, mesuré sur l'horloge monotone.

use std::time::{Duration, Instant};

/// Un panier dont les articles sont réservés pendant `DUREE`.
pub struct PanierReserve {
    debut: Instant,
}

impl PanierReserve {
    pub const DUREE: Duration = Duration::from_secs(15 * 60);

    pub fn ouvrir(maintenant: Instant) -> Self {
        PanierReserve { debut: maintenant }
    }

    /// Le temps restant, ou `None` si la réservation a expiré.
    /// `maintenant` est passé en paramètre : les tests choisissent l'heure.
    pub fn restant(&self, maintenant: Instant) -> Option<Duration> {
        Self::DUREE
            .checked_sub(maintenant.saturating_duration_since(self.debut))
            .filter(|d| !d.is_zero())
    }
}

/// « 14 min 05 s ».
pub fn afficher(d: Duration) -> String {
    format!("{} min {:02} s", d.as_secs() / 60, d.as_secs() % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_compte_a_rebours() {
        let t0 = Instant::now();
        let panier = PanierReserve::ouvrir(t0);
        assert_eq!(
            panier.restant(t0).map(afficher).as_deref(),
            Some("15 min 00 s")
        );
        let plus_tard = t0 + Duration::from_secs(55);
        assert_eq!(
            panier.restant(plus_tard).map(afficher).as_deref(),
            Some("14 min 05 s")
        );
        assert_eq!(panier.restant(t0 + PanierReserve::DUREE), None);
        assert_eq!(panier.restant(t0 + Duration::from_secs(3600)), None);
    }

    #[test]
    fn un_instant_anterieur_ne_panique_pas() {
        let t0 = Instant::now();
        let panier = PanierReserve::ouvrir(t0 + Duration::from_secs(10));
        assert_eq!(panier.restant(t0), Some(PanierReserve::DUREE));
    }
}
