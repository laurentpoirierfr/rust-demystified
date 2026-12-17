// Un programme de Rust 1.0 (mai 2015).
use std::collections::HashMap;

fn reserver(stock: &mut HashMap<String, u32>, reference: &str, n: u32) -> Result<u32, String> {
    let disponible = match stock.get_mut(reference) {
        Some(s) => s,
        None => return Err(format!("référence {} inconnue", reference)),
    };
    if *disponible < n {
        return Err(format!("{} : {} disponibles", reference, *disponible));
    }
    *disponible -= n;
    Ok(*disponible)
}

fn main() {
    let mut stock = HashMap::new();
    stock.insert("CAF-0042".to_string(), 1);
    for &(r, n) in [("CAF-0042", 1), ("CAF-0042", 1), ("THE-0001", 2)].iter() {
        match reserver(&mut stock, r, n) {
            Ok(reste) => println!("{} : réservé, reste {}", r, reste),
            Err(e) => println!("refusé : {}", e),
        }
    }
}
