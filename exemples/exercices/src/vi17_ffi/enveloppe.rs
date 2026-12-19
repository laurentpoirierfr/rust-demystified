//! VI.17.1 : une fonction sûre autour d'un accès non vérifié.

/// Le total des ventes de `n` jours à partir du jour `debut`, ou `None`
/// si la fenêtre sort du tableau.
pub fn total_fenetre(ventes: &[u64], debut: usize, n: usize) -> Option<u64> {
    let fin = debut.checked_add(n)?;
    if fin > ventes.len() {
        return None;
    }
    let mut total = 0;
    for i in debut..fin {
        // SAFETY : `debut <= i < fin <= ventes.len()`, vérifié juste au-dessus.
        total += unsafe { *ventes.get_unchecked(i) };
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::total_fenetre;

    #[test]
    fn dans_le_tableau() {
        let ventes = [120, 340, 90, 410, 200];
        assert_eq!(total_fenetre(&ventes, 1, 3), Some(840));
        assert_eq!(total_fenetre(&ventes, 5, 0), Some(0));
    }

    #[test]
    fn hors_du_tableau() {
        let ventes = [120, 340, 90];
        assert_eq!(total_fenetre(&ventes, 2, 2), None);
        assert_eq!(total_fenetre(&ventes, usize::MAX, 2), None);
    }
}
