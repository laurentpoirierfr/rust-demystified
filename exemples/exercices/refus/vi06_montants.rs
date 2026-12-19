// VI.6.1, le code de départ : les arguments sont inversés.
struct Centimes(u64);
struct Quantite(u32);

fn total_ligne(prix: Centimes, quantite: Quantite) -> Centimes {
    Centimes(prix.0 * quantite.0 as u64)
}

fn main() {
    let total = total_ligne(Quantite(3), Centimes(3490));
    println!("{}", total.0);
}
