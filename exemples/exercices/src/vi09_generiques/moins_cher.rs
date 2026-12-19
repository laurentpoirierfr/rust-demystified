//! VI.9.1 : le plus petit élément, pour tout type qui se compare.

/// Le plus petit élément d'une tranche ; le premier en cas d'égalité.
pub fn le_plus_petit<T: PartialOrd>(valeurs: &[T]) -> Option<&T> {
    let mut iter = valeurs.iter();
    let mut min = iter.next()?;
    for v in iter {
        if v < min {
            min = v;
        }
    }
    Some(min)
}

#[cfg(test)]
mod tests {
    use super::le_plus_petit;

    #[test]
    fn des_centimes_des_flottants_du_texte() {
        assert_eq!(le_plus_petit(&[3490_u64, 890, 4590]), Some(&890));
        assert_eq!(le_plus_petit(&[2.5_f64, 0.5, 1.0]), Some(&0.5));
        assert_eq!(le_plus_petit(&["thé", "café", "moulin"]), Some(&"café"));
        assert_eq!(le_plus_petit::<u64>(&[]), None);
    }
}
