//! VI.2.3 : le premier créneau de livraison libre.

/// Le premier créneau libre (jour, créneau), en parcourant les jours dans
/// l'ordre puis les créneaux de chaque jour ; `None` si tout est pris.
pub fn premier_libre(planning: &[[bool; 4]]) -> Option<(usize, usize)> {
    'recherche: {
        for (jour, creneaux) in planning.iter().enumerate() {
            for (creneau, &libre) in creneaux.iter().enumerate() {
                if libre {
                    break 'recherche Some((jour, creneau));
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::premier_libre;

    #[test]
    fn le_premier_dans_l_ordre() {
        let planning = [
            [false, false, false, false],
            [false, false, true, true],
            [true, true, true, true],
        ];
        assert_eq!(premier_libre(&planning), Some((1, 2)));
    }

    #[test]
    fn tout_est_pris() {
        assert_eq!(premier_libre(&[[false; 4]; 3]), None);
        assert_eq!(premier_libre(&[]), None);
    }
}
