// Quelques API stabilisées entre Rust 1.86 et Rust 1.100.
use std::collections::HashMap;
use std::mem::DropGuard;

fn main() {
    // 1.86 : deux emprunts mutables disjoints dans une table.
    let mut stock = HashMap::from([("CAF-0042", 3), ("FIL-0007", 500)]);
    if let [Some(moulins), Some(filtres)] = stock.get_disjoint_mut(["CAF-0042", "FIL-0007"]) {
        *moulins -= 1;
        *filtres -= 20;
    }
    println!("1.86 get_disjoint_mut : {:?} {:?}", stock["CAF-0042"], stock["FIL-0007"]);

    // 1.87 : retirer en parcourant.
    let mut commandes = vec![3490, 0, 200, 0, 4900];
    let vides: Vec<u32> = commandes.extract_if(.., |c| *c == 0).collect();
    println!("1.87 extract_if : {:?} restent, {} retirées", commandes, vides.len());

    // 1.95 : ajouter et modifier aussitôt.
    let mut lignes: Vec<(String, u32)> = Vec::new();
    let ligne = lignes.push_mut(("Moulin".into(), 1));
    ligne.1 += 1;
    println!("1.95 push_mut : {:?}", lignes);

    // 1.96 : vérifier un motif.
    std::assert_matches!(lignes.first(), Some((_, 2)));
    println!("1.96 assert_matches! : vérifié");

    // 1.100 : construire, basculer, rogner, et nettoyer à la sortie.
    let semaine = Vec::from_fn(7, |jour| jour as u32 * 10);
    let mut ouvert = false;
    ouvert.toggle();
    println!("1.100 Vec::from_fn : {:?} ; toggle : {} ; trim_prefix : {}", semaine, ouvert, "REF-CAF-0042".trim_prefix("REF-"));
    {
        let _nettoyage = DropGuard::new("panier-17", |p| println!("1.100 DropGuard : {p} libéré"));
        println!("1.100 traitement du panier");
    }
}
