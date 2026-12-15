// Refusé par le compilateur : une référence sur la première ligne du panier
// est gardée pendant que le panier grandit.

struct Ligne {
    produit: String,
    quantite: u32,
}

fn main() {
    let mut panier = Vec::with_capacity(1);
    panier.push(Ligne { produit: "Moulin à café".into(), quantite: 1 });
    let premiere = &mut panier[0];
    panier.push(Ligne { produit: "Filtre".into(), quantite: 2 });
    premiere.quantite = 3;
    println!("{} : {}", panier[0].produit, panier[0].quantite);
}
