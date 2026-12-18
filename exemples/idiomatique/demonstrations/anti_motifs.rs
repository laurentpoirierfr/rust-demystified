// Du code qui compile et fonctionne, mais que clippy signale : chaque
// fonction contient un anti-motif courant, corrigé dans le chapitre V.1.

use std::collections::HashMap;

// Un &Vec<u64> en paramètre : &[u64] accepterait aussi un tableau ou une tranche.
fn total(prix: &Vec<u64>) -> u64 {
    let mut somme = 0;
    // Une boucle sur des indices, pour lire v[i].
    for i in 0..prix.len() {
        somme += prix[i];
    }
    return somme;
}

// Un &String en paramètre, et un format! qui ne fait que recopier.
fn etiquette(nom: &String) -> String {
    format!("{}", nom)
}

// Comparer à true, et mesurer la longueur pour savoir si c'est vide.
fn a_traiter(payee: bool, lignes: &[u64]) -> bool {
    if payee == true && !(lignes.len() == 0) {
        true
    } else {
        false
    }
}

// Cloner un Copy, et cloner chaque élément à la main.
fn references(stock: &HashMap<String, u32>) -> Vec<String> {
    let seuil: u32 = 5;
    let mut refs: Vec<String> = stock
        .iter()
        .filter(|(_, n)| **n < seuil.clone())
        .map(|(r, _)| r)
        .map(|r| r.clone())
        .collect();
    refs.sort();
    refs
}

fn main() {
    let prix = vec![3490, 200, 4900];
    let nom = String::from("Moulin");
    let stock = HashMap::from([("CAF-0042".to_string(), 1), ("FIL-0007".to_string(), 500)]);
    println!(
        "{} {} {} {:?}",
        total(&prix),
        etiquette(&nom),
        a_traiter(true, &prix),
        references(&stock)
    );
}
