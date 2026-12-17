//! Le catalogue dans une HashMap : insertion, recherche, l'API entry, et
//! l'ordre d'itération.

use collections::catalogue;
use std::collections::{BTreeMap, HashMap};

fn main() {
    let produits = catalogue(12);
    let mut par_reference: HashMap<&str, &collections::Produit> = HashMap::new();
    for p in &produits {
        par_reference.insert(&p.reference, p);
    }
    println!("-- {} produits indexés par référence", par_reference.len());
    match par_reference.get("REF-000003") {
        Some(p) => println!("   REF-000003 : {} à {} centimes", p.nom, p.centimes),
        None => println!("   REF-000003 : inconnu"),
    }
    println!(
        "   REF-999999 : {:?}",
        par_reference.get("REF-999999").map(|p| &p.nom)
    );

    // L'API entry : une seule recherche pour « lire ou insérer ».
    let mut stock_par_categorie: HashMap<&str, u32> = HashMap::new();
    for p in &produits {
        *stock_par_categorie.entry(&p.categorie).or_insert(0) += p.stock;
    }
    println!("-- stock par catégorie, HashMap : ordre arbitraire");
    for (categorie, stock) in &stock_par_categorie {
        println!("   {categorie:<8} {stock:>3}");
    }
    let tries: BTreeMap<_, _> = stock_par_categorie.into_iter().collect();
    println!("-- la même, en BTreeMap : ordre des clés");
    for (categorie, stock) in &tries {
        println!("   {categorie:<8} {stock:>3}");
    }
}
