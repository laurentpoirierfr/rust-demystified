//! VI.16.3 : une règle qui cite sa propre condition, et l'hygiène des macros.

/// `regle!(condition)` rend `Ok(())`, ou une erreur qui cite la condition
/// telle qu'elle est écrite dans le code.
#[macro_export]
macro_rules! regle {
    ($condition:expr) => {
        if $condition {
            Ok(())
        } else {
            Err(concat!("règle non respectée : ", stringify!($condition)))
        }
    };
}

/// Une commande peut partir si elle est payée et pèse moins de 30 kg.
pub fn peut_partir(payee: bool, poids_grammes: u32) -> Result<(), &'static str> {
    regle!(payee)?;
    regle!(poids_grammes <= 30_000)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::peut_partir;

    #[test]
    fn le_message_cite_le_code() {
        assert_eq!(peut_partir(true, 1200), Ok(()));
        assert_eq!(peut_partir(false, 1200), Err("règle non respectée : payee"));
        assert_eq!(
            peut_partir(true, 31_000),
            Err("règle non respectée : poids_grammes <= 30_000")
        );
    }
}
