//! Du code `unsafe` en Rust pur, derrière une API sûre.

/// Coupe une tranche mutable en deux parts disjointes : ce que fait
/// `split_at_mut` de la bibliothèque standard.
pub fn separer_mut(tranche: &mut [u32], milieu: usize) -> (&mut [u32], &mut [u32]) {
    let longueur = tranche.len();
    // La vérification qui rend la suite sûre : sans elle, la seconde part
    // déborderait de la tranche.
    assert!(milieu <= longueur, "milieu {milieu} au-delà de {longueur}");
    let debut = tranche.as_mut_ptr();
    // SAFETY : [0, milieu) et [milieu, longueur) sont dans la tranche
    // (assert ci-dessus) et ne se chevauchent pas ; les deux emprunts
    // rendus ont la durée de vie de `tranche`, qui reste empruntée.
    unsafe {
        (
            std::slice::from_raw_parts_mut(debut, milieu),
            std::slice::from_raw_parts_mut(debut.add(milieu), longueur - milieu),
        )
    }
}

/// La somme des montants aux positions données, avec vérification des
/// bornes.
pub fn somme_indexee(montants: &[u32], positions: &[usize]) -> u64 {
    positions.iter().map(|&i| montants[i] as u64).sum()
}

/// La même, sans vérification : à l'appelant de garantir les positions.
///
/// # Safety
///
/// Chaque position doit être inférieure à `montants.len()`.
pub unsafe fn somme_indexee_sans_verification(montants: &[u32], positions: &[usize]) -> u64 {
    positions
        .iter()
        // SAFETY : garanti par l'appelant (voir # Safety).
        .map(|&i| unsafe { *montants.get_unchecked(i) } as u64)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separer_puis_modifier() {
        let mut prix = [3490, 790, 2450, 20];
        let (a, b) = separer_mut(&mut prix, 1);
        a[0] -= 100;
        b[2] += 5;
        assert_eq!(prix, [3390, 790, 2450, 25]);
    }

    #[test]
    fn sommes_identiques() {
        let montants = [10, 20, 30, 40];
        let positions = [3, 0, 3, 1];
        let sure = somme_indexee(&montants, &positions);
        // SAFETY : toutes les positions sont < 4.
        let rapide = unsafe { somme_indexee_sans_verification(&montants, &positions) };
        assert_eq!(sure, rapide);
    }
}
