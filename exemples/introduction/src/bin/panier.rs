//! Le panier corrigé : on reprend la ligne après l'ajout, au lieu de garder
//! une référence pendant que le panier grandit.

struct Ligne {
    produit: String,
    quantite: u32,
}

// Même construction que la version refusée (refus/panier.rs), pour comparer.
#[allow(clippy::vec_init_then_push)]
fn main() {
    let mut panier = Vec::with_capacity(1);
    panier.push(Ligne {
        produit: "Moulin à café".into(),
        quantite: 1,
    });
    panier.push(Ligne {
        produit: "Filtre".into(),
        quantite: 2,
    });
    let premiere = &mut panier[0]; // emprunt pris après l'ajout
    premiere.quantite = 3;
    println!("{} : {}", panier[0].produit, panier[0].quantite);
}
