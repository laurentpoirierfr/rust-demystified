//! VI.8.1 : les moyens de paiement, un trait et ses méthodes par défaut.

/// Ce que la caisse demande à un moyen de paiement.
pub trait MoyenPaiement {
    fn nom(&self) -> String;

    /// Les frais facturés au client ; aucun, sauf mention contraire.
    fn frais_centimes(&self, _montant_centimes: u64) -> u64 {
        0
    }

    /// Ce que le client paie au total.
    fn a_payer(&self, montant_centimes: u64) -> u64 {
        montant_centimes + self.frais_centimes(montant_centimes)
    }
}

pub struct Carte;
pub struct Virement;
/// Un paiement en plusieurs fois : 1 % de frais par échéance au-delà de la première.
pub struct EnPlusieursFois {
    pub echeances: u32,
}

impl MoyenPaiement for Carte {
    fn nom(&self) -> String {
        "carte".into()
    }
}

impl MoyenPaiement for Virement {
    fn nom(&self) -> String {
        "virement".into()
    }
}

impl MoyenPaiement for EnPlusieursFois {
    fn nom(&self) -> String {
        format!("en {} fois", self.echeances)
    }

    fn frais_centimes(&self, montant_centimes: u64) -> u64 {
        montant_centimes * (self.echeances.saturating_sub(1) as u64) / 100
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sans_frais_par_defaut() {
        assert_eq!(Carte.a_payer(10_000), 10_000);
        assert_eq!(Virement.frais_centimes(10_000), 0);
    }

    #[test]
    fn en_quatre_fois() {
        let m = EnPlusieursFois { echeances: 4 };
        assert_eq!(m.nom(), "en 4 fois");
        assert_eq!(m.a_payer(10_000), 10_300);
    }
}
