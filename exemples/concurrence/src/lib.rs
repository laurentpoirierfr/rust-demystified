//! Chapitre II.13 : le dernier moulin, vendu par plusieurs threads.

use std::sync::{Arc, Barrier, Mutex};
use std::thread;
use std::time::Duration;

/// Le temps que prend la vérification du paiement, entre la lecture du stock
/// et sa mise à jour. Assez long pour que tous les threads s'y croisent.
pub const PAIEMENT: Duration = Duration::from_millis(20);

/// `clients` threads achètent en même temps le dernier moulin. Le verrou est
/// pris pour lire le stock, rendu, puis repris pour le décrémenter : chaque
/// accès est protégé, la transaction ne l'est pas. Rend le nombre de ventes.
pub fn vendre_verrou_par_acces(clients: usize) -> (usize, i64) {
    let stock = Arc::new(Mutex::new(1_i64));
    let depart = Arc::new(Barrier::new(clients));
    let ventes: Vec<_> = (0..clients)
        .map(|_| {
            let stock = Arc::clone(&stock);
            let depart = Arc::clone(&depart);
            thread::spawn(move || {
                depart.wait();
                let disponible = *stock.lock().unwrap() > 0;
                if disponible {
                    thread::sleep(PAIEMENT);
                    *stock.lock().unwrap() -= 1;
                }
                disponible
            })
        })
        .collect();
    let vendus = ventes
        .into_iter()
        .map(|v| v.join().unwrap())
        .filter(|&vendu| vendu)
        .count();
    let reste = *stock.lock().unwrap();
    (vendus, reste)
}

/// La même vente, avec le verrou tenu de la lecture à la mise à jour.
pub fn vendre_verrou_par_transaction(clients: usize) -> (usize, i64) {
    let stock = Arc::new(Mutex::new(1_i64));
    let depart = Arc::new(Barrier::new(clients));
    let ventes: Vec<_> = (0..clients)
        .map(|_| {
            let stock = Arc::clone(&stock);
            let depart = Arc::clone(&depart);
            thread::spawn(move || {
                depart.wait();
                let mut stock = stock.lock().unwrap();
                if *stock > 0 {
                    thread::sleep(PAIEMENT);
                    *stock -= 1;
                    true
                } else {
                    false
                }
            })
        })
        .collect();
    let vendus = ventes
        .into_iter()
        .map(|v| v.join().unwrap())
        .filter(|&vendu| vendu)
        .count();
    let reste = *stock.lock().unwrap();
    (vendus, reste)
}
