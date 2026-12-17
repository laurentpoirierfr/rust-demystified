//! Ce que coûtent structures et énumérations en mémoire.

use enumerations::{Centimes, CommandePlate, Etat};
use std::mem::size_of;

#[allow(dead_code)]
enum Couleur {
    Rouge,
    Vert,
    Bleu,
}

fn main() {
    println!("-- tailles en octets");
    println!(
        "   Centimes                   {:>3}   (u32 : {})",
        size_of::<Centimes>(),
        size_of::<u32>()
    );
    println!("   Couleur (3 variantes vides) {:>2}", size_of::<Couleur>());
    println!("   String                     {:>3}", size_of::<String>());
    println!("   Etat (énumération)         {:>3}", size_of::<Etat>());
    println!(
        "   CommandePlate (booléens)   {:>3}",
        size_of::<CommandePlate>()
    );
    println!("-- Option : la valeur absente coûte-t-elle de la place ?");
    println!(
        "   u32 {}  Option<u32> {}",
        size_of::<u32>(),
        size_of::<Option<u32>>()
    );
    println!(
        "   &Etat {}  Option<&Etat> {}",
        size_of::<&Etat>(),
        size_of::<Option<&Etat>>()
    );
    println!(
        "   Box<Etat> {}  Option<Box<Etat>> {}",
        size_of::<Box<Etat>>(),
        size_of::<Option<Box<Etat>>>()
    );
    println!(
        "   String {}  Option<String> {}",
        size_of::<String>(),
        size_of::<Option<String>>()
    );
}
