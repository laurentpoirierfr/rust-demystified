// Refusé : l'index emprunte les références du catalogue, puis le catalogue
// est vidé alors que l'index sert encore.
use std::collections::HashMap;

fn main() {
    let mut catalogue = vec![String::from("REF-000001"), String::from("REF-000002")];
    let mut index: HashMap<&str, usize> = HashMap::new();
    for (i, r) in catalogue.iter().enumerate() {
        index.insert(r, i);
    }
    catalogue.clear();
    println!("{:?}", index.get("REF-000001"));
}
