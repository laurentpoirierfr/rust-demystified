// Un emprunt qui se termine à sa dernière utilisation : accepté depuis les
// durées de vie non lexicales (NLL), refusé avant.
use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<&str, u32> = HashMap::new();
    stock.insert("CAF-0042", 1);

    let moulins = stock.get_mut("CAF-0042").unwrap();
    *moulins -= 1;
    // L'emprunt mutable `moulins` n'est plus utilisé : on peut relire.
    stock.insert("FIL-0007", 500);
    println!("{} références", stock.len());

    // Le cas classique : chercher, sinon insérer.
    let quantite = match stock.get("THE-0001") {
        Some(q) => *q,
        None => {
            stock.insert("THE-0001", 0);
            0
        }
    };
    println!("thé : {}", quantite);
}
