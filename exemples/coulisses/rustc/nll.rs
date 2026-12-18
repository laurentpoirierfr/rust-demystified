// Accepté : l'emprunt s'arrête à sa dernière utilisation, avant l'ajout.
fn main() {
    let mut panier = vec![String::from("moulin")];
    let premier = &panier[0];
    println!("premier article : {premier}");
    panier.push(String::from("filtre"));
    println!("{} articles", panier.len());
}
