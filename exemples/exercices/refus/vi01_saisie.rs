// VI.1.3, le code de départ : la saisie est nettoyée en place.
fn main() {
    let saisie = " 12 ";
    saisie = saisie.trim();
    let quantite: u32 = saisie.parse().unwrap();
    println!("{quantite}");
}
