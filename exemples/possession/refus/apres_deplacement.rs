// Refusé : le panier a été déplacé dans la commande, puis réutilisé.
struct Panier {
    lignes: Vec<String>,
}

struct Commande {
    lignes: Vec<String>,
}

fn valider(panier: Panier) -> Commande {
    Commande { lignes: panier.lignes }
}

fn main() {
    let panier = Panier { lignes: vec!["Moulin".to_string()] };
    let commande = valider(panier);
    println!("{} lignes commandées", commande.lignes.len());
    println!("{} lignes dans le panier", panier.lignes.len());
}
