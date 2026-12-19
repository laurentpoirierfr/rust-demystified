//! VI.13.2 : le dernier moulin, disputé par plusieurs clients à la fois.

use std::sync::{Arc, Mutex};
use std::thread;

/// Lance `clients` achats simultanés d'un article dont il reste `stock`
/// exemplaires, et rend le nombre d'achats réussis et le stock final.
pub fn soldes(stock: u32, clients: u32) -> (u32, u32) {
    let stock = Arc::new(Mutex::new(stock));
    let fils: Vec<_> = (0..clients)
        .map(|_| {
            let stock = Arc::clone(&stock);
            thread::spawn(move || {
                // Lire et décrémenter sous le même verrou : personne ne peut
                // passer entre les deux.
                let mut s = stock.lock().expect("verrou empoisonné");
                if *s > 0 {
                    *s -= 1;
                    true
                } else {
                    false
                }
            })
        })
        .collect();
    let reussis = fils
        .into_iter()
        .map(|f| f.join().expect("un fil a paniqué") as u32)
        .sum();
    let reste = *stock.lock().expect("verrou empoisonné");
    (reussis, reste)
}

#[cfg(test)]
mod tests {
    use super::soldes;

    #[test]
    fn jamais_plus_que_le_stock() {
        for _ in 0..50 {
            assert_eq!(soldes(1, 16), (1, 0));
            assert_eq!(soldes(5, 16), (5, 0));
            assert_eq!(soldes(20, 16), (16, 4));
        }
    }
}
