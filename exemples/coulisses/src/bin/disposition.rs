//! La disposition des types en mémoire : ordre des champs, remplissage, niches.

use std::mem::{align_of, offset_of, size_of};
use std::num::NonZeroU32;

#[allow(dead_code)]
struct Ligne {
    quantite: u8,
    prix_centimes: u64,
    remise_pourcent: u16,
    produit: u32,
}

#[allow(dead_code)]
#[repr(C)]
struct LigneC {
    quantite: u8,
    prix_centimes: u64,
    remise_pourcent: u16,
    produit: u32,
}

#[allow(dead_code)]
enum Etat {
    Panier,
    Payee,
    Expediee,
    Livree,
}

#[allow(dead_code)]
struct Produit {
    nom: String,
}

macro_rules! champs {
    ($t:ty) => {
        println!(
            "   {:<7} taille {:>2}, alignement {} : quantite à {:>2}, prix_centimes à {:>2}, remise_pourcent à {:>2}, produit à {:>2}",
            stringify!($t),
            size_of::<$t>(),
            align_of::<$t>(),
            offset_of!($t, quantite),
            offset_of!($t, prix_centimes),
            offset_of!($t, remise_pourcent),
            offset_of!($t, produit),
        );
    };
}

macro_rules! tailles {
    ($($t:ty),* $(,)?) => {
        $(println!("   {:<28} {:>2} octets", stringify!($t), size_of::<$t>());)*
    };
}

fn main() {
    println!("-- une ligne de commande : u8, u64, u16, u32 (15 octets utiles)");
    champs!(Ligne);
    champs!(LigneC);

    println!("-- des niches : Option sans octet de plus");
    tailles!(
        &Produit,
        Option<&Produit>,
        Box<Produit>,
        Option<Box<Produit>>,
        String,
        Option<String>,
        NonZeroU32,
        Option<NonZeroU32>,
        u32,
        Option<u32>,
        bool,
        Option<bool>,
        Option<Option<bool>>,
        char,
        Option<char>,
        Etat,
        Option<Etat>,
    );

    // Une observation, pas une garantie : la disposition de ces types n'est
    // pas promise par le langage, sauf pour les cas documentés (&T, Box<T>,
    // NonZero*).
    let octet = |o: Option<bool>| unsafe { std::mem::transmute::<Option<bool>, u8>(o) };
    let octet2 =
        |o: Option<Option<bool>>| unsafe { std::mem::transmute::<Option<Option<bool>>, u8>(o) };
    println!("-- l'octet d'un bool et de ses Option");
    println!(
        "   Some(false) {}, Some(true) {}, None {}, Some(None) {}, None (Option<Option<bool>>) {}",
        octet(Some(false)),
        octet(Some(true)),
        octet(None),
        octet2(Some(None)),
        octet2(None)
    );
}
