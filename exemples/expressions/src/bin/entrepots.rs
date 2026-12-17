//! Préparer une commande : chercher chaque produit dans les entrepôts, avec
//! des boucles imbriquées et une étiquette.

fn main() {
    let entrepots = [
        ("Lyon", [("Moulin", 0), ("Filtre", 120), ("Tasse", 8)]),
        ("Lille", [("Moulin", 2), ("Filtre", 0), ("Tasse", 0)]),
    ];
    let commande = ["Filtre", "Moulin", "Théière"];

    'produits: for produit in commande {
        for (ville, stocks) in &entrepots {
            for (nom, quantite) in stocks {
                if *nom == produit && *quantite > 0 {
                    println!("   {produit:<8} : expédié depuis {ville}");
                    continue 'produits;
                }
            }
        }
        println!("   {produit:<8} : introuvable, commande incomplète");
    }

    // while : tant que la condition tient.
    let mut stock = 3;
    while stock > 0 {
        stock -= 1;
    }
    println!("   while : stock {stock}");

    // for sur un intervalle, et sur un itérateur numéroté.
    let total: u32 = (1..=4).sum();
    println!("   (1..=4).sum() = {total}");
    for (numero, produit) in commande.iter().enumerate() {
        println!("   ligne {} : {produit}", numero + 1);
    }
}
