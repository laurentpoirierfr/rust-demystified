//! Copy et Clone : ce qui se copie seul, ce qui se duplique, et ce que cela
//! coûte. Mesure : déplacer puis cloner un panier de 100 000 lignes.

use possession::Panier;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    // Copy : un entier se copie, l'original reste utilisable.
    let stock: u32 = 3;
    let copie = stock;
    println!("-- Copy : stock = {stock}, copie = {copie}");

    // Clone : une duplication explicite, avec un nouveau tampon sur le tas.
    let mut panier = Panier::default();
    panier.ajouter("Moulin", 1, 3490);
    let double = panier.clone();
    println!(
        "-- Clone : même tampon sur le tas : {}, totaux {} et {}",
        panier.lignes.as_ptr() == double.lignes.as_ptr(),
        panier.total(),
        double.total()
    );

    // Coût : un panier de 100 000 lignes, chaque produit avec son nom.
    let mut gros = Panier::default();
    for i in 0..100_000 {
        gros.ajouter(&format!("Produit {i}"), 1 + i % 3, 100 + i % 900);
    }
    let mut deplacer = f64::MAX;
    let mut cloner = f64::MAX;
    for _ in 0..7 {
        let debut = Instant::now();
        let clone = black_box(gros.clone());
        cloner = cloner.min(debut.elapsed().as_secs_f64());
        drop(clone);

        let debut = Instant::now();
        let deplace = black_box(gros);
        deplacer = deplacer.min(debut.elapsed().as_secs_f64());
        gros = deplace;
    }
    println!("-- 100 000 lignes, meilleur de 7 passages");
    println!("   déplacer : {:>9.3} µs", deplacer * 1e6);
    println!("   cloner   : {:>9.3} µs", cloner * 1e6);
}
