//! Les promotions saisonnières (fonctionnalité `promotions`).

use crate::catalogue::Centimes;

/// 20 % pendant les soldes.
pub fn soldes(prix: Centimes) -> Centimes {
    Centimes(prix.0 - prix.0 / 5)
}
