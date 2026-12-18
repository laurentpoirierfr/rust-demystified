// Compilé par rustc +nightly -Zprint-type-sizes : la disposition d'une enum.
#![allow(dead_code)]

pub enum Paiement {
    Carte { numero: [u8; 16], expiration: u16 },
    Virement { iban: String },
    Especes,
}

pub fn main() {
    let _p = Paiement::Especes;
}
