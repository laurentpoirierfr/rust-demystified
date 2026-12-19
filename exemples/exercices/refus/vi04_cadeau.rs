// VI.4.1, le code de départ.
struct Ligne {
    reference: String,
    quantite: u32,
}

fn ajouter_cadeau(panier: &mut Vec<Ligne>) {
    for ligne in panier.iter() {
        if ligne.quantite >= 10 {
            panier.push(Ligne { reference: "CAD-0001".into(), quantite: 1 });
        }
    }
}

fn main() {
    let mut panier = vec![Ligne { reference: "CAF-0042".into(), quantite: 10 }];
    ajouter_cadeau(&mut panier);
    println!("{} lignes, dont {}", panier.len(), panier[0].reference);
}
