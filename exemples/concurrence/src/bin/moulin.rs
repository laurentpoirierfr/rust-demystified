//! Le dernier moulin, acheté par 8 clients en même temps.

use concurrence::{PAIEMENT, vendre_verrou_par_acces, vendre_verrou_par_transaction};
use std::time::Instant;

fn main() {
    println!(
        "-- 8 clients, 1 moulin en stock, paiement de {} ms",
        PAIEMENT.as_millis()
    );
    for _ in 0..3 {
        let (vendus, reste) = vendre_verrou_par_acces(8);
        println!("   verrou par accès        : {vendus} moulins vendus, stock final {reste}");
    }
    for _ in 0..3 {
        let debut = Instant::now();
        let (vendus, reste) = vendre_verrou_par_transaction(8);
        println!(
            "   verrou par transaction  : {vendus} moulin vendu, stock final {reste} · {} ms",
            debut.elapsed().as_millis()
        );
    }
}
