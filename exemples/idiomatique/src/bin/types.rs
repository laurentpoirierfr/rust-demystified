//! Des nouveaux types : coût nul, sens vérifié, validation à la construction.

use idiomatique::types::{Centimes, Quantite, Reference};
use std::mem::size_of;

fn main() {
    println!("-- un nouveau type ne coûte rien");
    println!(
        "   u64 : {} octets ; Centimes : {} octets ; Option<Centimes> : {} octets",
        size_of::<u64>(),
        size_of::<Centimes>(),
        size_of::<Option<Centimes>>()
    );
    println!(
        "   String : {} octets ; Reference : {} octets ; Option<Reference> : {} octets",
        size_of::<String>(),
        size_of::<Reference>(),
        size_of::<Option<Reference>>()
    );

    println!("-- une référence se construit en vérifiant");
    for texte in ["CAF-0042", "caf-0042", "CAF-42", "CAF-00421"] {
        match Reference::try_from(texte) {
            Ok(r) => println!("   {texte:<10} Ok, rayon {}", r.rayon()),
            Err(e) => println!("   {texte:<10} Err : {e}"),
        }
    }

    println!("-- des montants qui s'additionnent, et se multiplient par une quantité");
    let ligne = Centimes::new(3490).fois(Quantite::from(2)) + Centimes::new(200).fois(10.into());
    println!("   2 × 34,90 € + 10 × 2,00 € = {ligne}");
}
