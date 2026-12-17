// Refusé : le panier est déplacé au premier tour de boucle.
fn envoyer(lignes: Vec<String>) {
    println!("{} lignes envoyées", lignes.len());
}

fn main() {
    let lignes = vec!["Moulin".to_string(), "Filtre".to_string()];
    for entrepot in ["Lyon", "Lille"] {
        println!("{entrepot}");
        envoyer(lignes);
    }
}
