//! VI.15.1 : un prix qu'on ne peut pas construire invalide.

pub mod tarif {
    /// Un prix de vente, entre 0,01 € et 10 000 €. Le champ est privé :
    /// hors de ce module, un `Prix` ne s'obtient que par `Prix::new`.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Prix {
        centimes: u64,
    }

    impl Prix {
        pub const MAX_CENTIMES: u64 = 1_000_000;

        pub fn new(centimes: u64) -> Option<Prix> {
            (1..=Self::MAX_CENTIMES)
                .contains(&centimes)
                .then_some(Prix { centimes })
        }

        pub fn centimes(self) -> u64 {
            self.centimes
        }

        /// Une remise ne descend jamais sous un centime.
        pub fn remise(self, pourcent: u64) -> Prix {
            let centimes = self.centimes - self.centimes * pourcent.min(100) / 100;
            Prix {
                centimes: centimes.max(1),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::tarif::Prix;

    #[test]
    fn seuls_les_prix_valides() {
        assert_eq!(Prix::new(3490).map(Prix::centimes), Some(3490));
        assert_eq!(Prix::new(0), None);
        assert_eq!(Prix::new(Prix::MAX_CENTIMES + 1), None);
    }

    #[test]
    fn la_remise_garde_l_invariant() {
        let p = Prix::new(3490).unwrap();
        assert_eq!(p.remise(20).centimes(), 2792);
        assert_eq!(p.remise(100).centimes(), 1);
        assert_eq!(p.remise(250).centimes(), 1);
    }
}
