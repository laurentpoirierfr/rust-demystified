// Refusé par le vérificateur d'emprunts actuel, accepté par Polonius.
use std::collections::HashMap;

fn obtenir_ou_inserer(cache: &mut HashMap<u32, String>, cle: u32) -> &String {
    if let Some(v) = cache.get(&cle) {
        return v;
    }
    cache.insert(cle, format!("produit {cle}"));
    cache.get(&cle).unwrap()
}

fn main() {
    let mut cache = HashMap::new();
    println!("{}", obtenir_ou_inserer(&mut cache, 42));
    println!("{}", obtenir_ou_inserer(&mut cache, 42));
}
