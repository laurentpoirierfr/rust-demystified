// Refusé : huit fils d'exécution modifient le même stock sans protection.
use std::thread;

fn main() {
    let mut stock: u32 = 100_000;
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..12_500 {
                    stock -= 1;
                }
            });
        }
    });
    println!("stock final {stock}");
}
