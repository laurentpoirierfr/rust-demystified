//! VI.15.3 : un trait public qu'on ne peut pas implémenter ailleurs.

pub mod paiement {
    mod prive {
        /// Public, dans un module privé : nommable ici, pas au-dehors.
        pub trait Scelle {}
    }

    /// Les moyens de paiement acceptés par la boutique. Seuls ceux de ce
    /// module existent : le trait est scellé.
    pub trait Moyen: prive::Scelle {
        fn code(&self) -> &'static str;
    }

    pub struct Carte;
    pub struct Virement;

    impl prive::Scelle for Carte {}
    impl prive::Scelle for Virement {}

    impl Moyen for Carte {
        fn code(&self) -> &'static str {
            "CB"
        }
    }

    impl Moyen for Virement {
        fn code(&self) -> &'static str {
            "VIR"
        }
    }

    /// Le code à transmettre à la banque.
    pub fn transmettre(moyen: &dyn Moyen) -> String {
        format!("PAIEMENT {}", moyen.code())
    }
}

#[cfg(test)]
mod tests {
    use super::paiement::{Carte, Virement, transmettre};

    #[test]
    fn les_moyens_connus() {
        assert_eq!(transmettre(&Carte), "PAIEMENT CB");
        assert_eq!(transmettre(&Virement), "PAIEMENT VIR");
    }
}
