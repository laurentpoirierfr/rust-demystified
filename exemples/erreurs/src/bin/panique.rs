//! unwrap et expect : la panique, quand l'erreur n'est pas traitée.

fn main() {
    let saisie = std::env::args().nth(1).unwrap_or_default();
    let quantite: u32 = saisie.parse().expect("la quantité doit être un entier");
    println!("quantité : {quantite}");
}
