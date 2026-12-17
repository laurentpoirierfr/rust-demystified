// Refusé : on n'ajoute pas un nombre nu à un instant ; il faut dire l'unité.
use std::time::Instant;

fn main() {
    let debut = Instant::now();
    let echeance = debut + 30;
    println!("{echeance:?}");
}
