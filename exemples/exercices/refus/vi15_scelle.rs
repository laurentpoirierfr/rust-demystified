// VI.15.3 : un moyen de paiement ajouté hors du module.
mod paiement {
    mod prive {
        pub trait Scelle {}
    }

    pub trait Moyen: prive::Scelle {
        fn code(&self) -> &'static str;
    }
}

struct Bitcoin;

impl paiement::prive::Scelle for Bitcoin {}

impl paiement::Moyen for Bitcoin {
    fn code(&self) -> &'static str {
        "BTC"
    }
}

fn main() {
    let _ = Bitcoin;
}
