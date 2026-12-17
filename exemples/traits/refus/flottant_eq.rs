// Refusé : un prix en f64 n'est pas Eq (NaN n'est pas égal à lui-même), ni
// Ord : une ligne qui en contient un ne l'est pas non plus.
#[derive(PartialEq, Eq)]
struct Ligne {
    produit: String,
    prix: f64,
}

fn main() {
    let mut prix = vec![34.9, 0.2, f64::NAN];
    prix.sort();
}
