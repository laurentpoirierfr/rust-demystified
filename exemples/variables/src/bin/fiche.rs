//! La fiche du moulin : liaisons immuables, `mut`, masquage et constante.

/// Le taux de TVA, en pour cent : une constante, connue à la compilation.
const TVA_POURCENT: u32 = 20;

fn main() {
    let nom = "Moulin";
    let prix_ht_centimes: u32 = 2908; // immuable : le prix ne change pas ici
    let mut stock = 3; // mutable : il baisse à chaque vente
    stock -= 1;

    // La quantité arrive en texte depuis le formulaire, puis devient un
    // nombre : la même variable est redéfinie, avec un autre type.
    let quantite = " 2 ";
    let quantite: u32 = quantite.trim().parse().expect("quantité invalide");

    let prix_ttc = prix_ht_centimes * (100 + TVA_POURCENT) / 100;
    println!("{nom} : {prix_ttc} centimes TTC, {stock} en stock");
    println!("{quantite} moulins : {} centimes", quantite * prix_ttc);
}
