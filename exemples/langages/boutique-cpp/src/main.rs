//! Rust et C++ avec cxx : un pont déclaré une fois, vérifié des deux côtés à
//! la compilation. Les exceptions C++ deviennent des `Result`.

#[cxx::bridge(namespace = "fournisseur")]
mod ffi {
    unsafe extern "C++" {
        include!("boutique-cpp/cpp/tarifs.h");

        type Tarifs;
        fn nouveaux_tarifs() -> UniquePtr<Tarifs>;
        fn prix_achat(self: &Tarifs, reference: &str) -> Result<u64>;
        fn prix_lot(self: &Tarifs, reference: &str, quantite: u32) -> Result<u64>;
    }

    extern "Rust" {
        fn remise(prix_centimes: u64, quantite: u32) -> u64;
    }
}

fn remise(prix_centimes: u64, quantite: u32) -> u64 {
    boutique_tarif::remise(prix_centimes, quantite)
}

fn main() {
    let tarifs = ffi::nouveaux_tarifs();
    for reference in ["CAF-0042", "XYZ-9999"] {
        match tarifs.prix_achat(reference) {
            Ok(prix) => println!("   prix_achat({reference}) = {prix}"),
            Err(e) => println!("   prix_achat({reference}) : Err(\"{}\")", e.what()),
        }
    }
    match tarifs.prix_lot("CAF-0042", 10) {
        Ok(prix) => println!("   prix_lot(CAF-0042, 10) = {prix} (C++ appelle la remise Rust)"),
        Err(e) => println!("   prix_lot : Err(\"{}\")", e.what()),
    }
}
