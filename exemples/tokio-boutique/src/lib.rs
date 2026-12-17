//! Chapitre III.5 : le service de préparation des commandes.

use std::time::Instant;

/// Un horodatage relatif au démarrage, en millisecondes, pour les journaux.
pub struct Horloge(Instant);

impl Horloge {
    pub fn new() -> Self {
        Horloge(Instant::now())
    }

    /// Les millisecondes écoulées, arrondies à la dizaine : les journaux
    /// restent lisibles et comparables d'une exécution à l'autre.
    pub fn ms(&self) -> u128 {
        (self.0.elapsed().as_millis() + 5) / 10 * 10
    }
}

impl Default for Horloge {
    fn default() -> Self {
        Self::new()
    }
}
