// Refusé : un chemin n'est pas une chaîne ; il peut ne pas être en UTF-8.
use std::path::PathBuf;

fn afficher(nom: &str) {
    println!("{nom}");
}

fn main() {
    let chemin = PathBuf::from("fournisseurs").join("cafe-du-monde.csv");
    afficher(&chemin);
}
