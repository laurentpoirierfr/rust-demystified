//! Un utilisateur de la crate : il ne voit que l'API publique.

use noyau::prelude::*;

fn main() {
    let mut moulin = Produit::new("REF-1", "Moulin", Centimes(3490));
    let filtre = Produit::new("REF-2", "Filtre", Centimes(20));
    println!("-- {} à {}", moulin.nom, moulin.prix());
    println!("   {:?}", moulin.changer_prix(Centimes(0)));
    moulin.changer_prix(Centimes(3290)).unwrap();

    let mut panier = Panier::new();
    panier.ajouter(moulin, 1);
    panier.ajouter(filtre.clone(), 9);
    println!(
        "-- 10 articles : total {}, marge {}",
        panier.total(),
        panier.marge()
    );

    #[cfg(feature = "promotions")]
    println!(
        "-- soldes : le moulin à {}",
        noyau::promotions::soldes(Centimes(3290))
    );
    #[cfg(not(feature = "promotions"))]
    println!("-- fonctionnalité promotions absente");
}
