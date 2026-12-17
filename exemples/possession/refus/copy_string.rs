// Refusé : une ligne contient un String, qui possède un tampon sur le tas :
// elle ne peut pas être Copy.
#[derive(Clone, Copy)]
struct Ligne {
    produit: String,
    quantite: u32,
}

fn main() {
    let ligne = Ligne { produit: "Moulin".to_string(), quantite: 1 };
    let copie = ligne;
    println!("{} {}", ligne.quantite, copie.produit);
}
