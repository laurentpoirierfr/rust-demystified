// Refusé : rendre une référence vers une valeur créée dans la fonction.
fn libelle(produit: &str, quantite: u32) -> &str {
    let texte = format!("{quantite} × {produit}");
    &texte
}

fn main() {
    println!("{}", libelle("Moulin", 1));
}
