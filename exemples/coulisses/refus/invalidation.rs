// Refusé : une référence dans un vecteur, puis un ajout qui peut le déplacer.
fn main() {
    let mut panier = vec![String::from("moulin")];
    let premier = &panier[0];
    panier.push(String::from("filtre"));
    println!("{premier}");
}
