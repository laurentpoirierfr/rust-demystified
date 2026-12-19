//! VI.1.2 : le total d'une ligne, et le stock après une remise en rayon.

/// Le total d'une ligne en centimes, ou `None` s'il ne tient pas dans un `u32`.
pub fn total_ligne(prix_centimes: u32, quantite: u32) -> Option<u32> {
    prix_centimes.checked_mul(quantite)
}

/// Le prix après une remise en centimes : jamais négatif.
pub fn prix_remise(prix_centimes: u32, remise_centimes: u32) -> u32 {
    prix_centimes.saturating_sub(remise_centimes)
}

/// Le stock après une commande, ou `None` s'il ne suffit pas.
pub fn retirer(stock: u32, quantite: u32) -> Option<u32> {
    stock.checked_sub(quantite)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_ordinaire() {
        assert_eq!(total_ligne(3490, 3), Some(10470));
    }

    #[test]
    fn total_trop_grand() {
        // 4 milliards de centimes : 40 millions d'euros, au-delà d'un u32.
        assert_eq!(total_ligne(1_000_000, 5_000), None);
    }

    #[test]
    fn une_remise_ne_rend_pas_un_prix_negatif() {
        assert_eq!(prix_remise(3490, 500), 2990);
        assert_eq!(prix_remise(300, 500), 0);
    }

    #[test]
    fn le_dernier_moulin_ne_se_vend_pas_deux_fois() {
        assert_eq!(retirer(1, 1), Some(0));
        assert_eq!(retirer(0, 1), None);
    }
}
