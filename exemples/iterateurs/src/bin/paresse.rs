//! Les adaptateurs sont paresseux : rien ne se passe avant la consommation.

use iterateurs::{ca_par_categorie, ventes};

fn main() {
    let prix = [3490, 20, 2450, 790];
    println!("-- construction de la chaîne");
    let chaine = prix.iter().map(|p| {
        println!("   map {p}");
        p * 2
    });
    println!("-- consommation par take(2).collect()");
    let deux: Vec<u32> = chaine.take(2).collect();
    println!("   résultat {deux:?}");

    println!("-- chiffre d'affaires par catégorie, 1 000 000 de ventes");
    let ventes = ventes(1_000_000);
    let ca = ca_par_categorie(&ventes);
    for (categorie, total) in ca.iter().enumerate() {
        println!("   catégorie {categorie} : {:>12} centimes", total);
    }
    let meilleure = ca
        .iter()
        .enumerate()
        .max_by_key(|&(_, t)| t)
        .map(|(c, _)| c);
    println!("   meilleure catégorie : {meilleure:?}");
    let remboursees = ventes.iter().filter(|v| v.remboursee).count();
    println!("   ventes remboursées : {remboursees}");
}
