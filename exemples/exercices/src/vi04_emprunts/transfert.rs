//! VI.4.3 : transférer du stock entre deux entrepôts.

/// Déplace `quantite` articles de l'entrepôt `de` vers l'entrepôt `vers`.
pub fn transferer(
    stocks: &mut [u32],
    de: usize,
    vers: usize,
    quantite: u32,
) -> Result<(), &'static str> {
    let [source, cible] = stocks
        .get_disjoint_mut([de, vers])
        .map_err(|_| "entrepôts invalides")?;
    *source = source.checked_sub(quantite).ok_or("stock insuffisant")?;
    *cible += quantite;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::transferer;

    #[test]
    fn un_transfert() {
        let mut stocks = [10, 2, 0];
        assert_eq!(transferer(&mut stocks, 0, 2, 4), Ok(()));
        assert_eq!(stocks, [6, 2, 4]);
    }

    #[test]
    fn refus_sans_rien_modifier() {
        let mut stocks = [10, 2, 0];
        assert_eq!(transferer(&mut stocks, 1, 0, 3), Err("stock insuffisant"));
        assert_eq!(transferer(&mut stocks, 1, 1, 1), Err("entrepôts invalides"));
        assert_eq!(transferer(&mut stocks, 0, 7, 1), Err("entrepôts invalides"));
        assert_eq!(stocks, [10, 2, 0]);
    }
}
