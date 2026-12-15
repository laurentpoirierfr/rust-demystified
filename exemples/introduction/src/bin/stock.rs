//! Le dernier moulin en stock, demandé par deux clients en même temps.
//! Le stock est protégé par un `Mutex` : une seule vente aboutit.

use std::sync::Mutex;
use std::thread;

fn main() {
    let stock = Mutex::new(1_u32);
    let ventes = Mutex::new(Vec::new());

    thread::scope(|s| {
        for client in ["Alice", "Bruno"] {
            let (stock, ventes) = (&stock, &ventes);
            s.spawn(move || {
                let mut restant = stock.lock().unwrap();
                if *restant > 0 {
                    *restant -= 1;
                    ventes.lock().unwrap().push(client);
                }
            });
        }
    });

    let ventes = ventes.into_inner().unwrap();
    println!("ventes : {}", ventes.len());
    println!("stock restant : {}", stock.into_inner().unwrap());
}
