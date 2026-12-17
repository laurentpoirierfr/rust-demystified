// Refusé : ajouter au panier pendant qu'on le parcourt. Le Vec pourrait se
// réallouer, et la boucle lirait l'ancien tampon (chapitre I.1).
struct Ligne {
    produit: String,
    quantite: u32,
}

fn main() {
    let mut lignes = vec![Ligne { produit: "Café en grains".to_string(), quantite: 3 }];
    for ligne in &lignes {
        if ligne.produit == "Café en grains" {
            // Offert : un filtre par paquet de café.
            lignes.push(Ligne { produit: "Filtre".to_string(), quantite: ligne.quantite });
        }
    }
    println!("{} lignes", lignes.len());
}
