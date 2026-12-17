//! Huit fils d'exécution retirent chacun 12 500 articles d'un stock de
//! 100 000, avec un compteur atomique : le résultat est toujours 0.

use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

fn main() {
    for essai in 1..=5 {
        let stock = AtomicU32::new(100_000);
        thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    for _ in 0..12_500 {
                        stock.fetch_sub(1, Ordering::Relaxed);
                    }
                });
            }
        });
        println!("   essai {essai} : stock final {}", stock.into_inner());
    }
}
