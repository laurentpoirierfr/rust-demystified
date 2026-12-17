//! Lancer des threads : spawn et move, puis thread::scope pour emprunter.

use std::thread;

fn main() {
    let commandes = vec![3490_u32, 790, 2450, 20, 7990, 1290];

    // spawn : le thread peut survivre à main, il doit posséder ses données.
    let copie = commandes.clone();
    let total = thread::spawn(move || copie.iter().sum::<u32>())
        .join()
        .unwrap();
    println!("-- spawn + move : total {total} centimes");

    // scope : les threads finissent avant la fin du bloc, ils peuvent
    // emprunter.
    let (moitie_a, moitie_b) = commandes.split_at(commandes.len() / 2);
    let (a, b) = thread::scope(|s| {
        let a = s.spawn(|| moitie_a.iter().sum::<u32>());
        let b = s.spawn(|| moitie_b.iter().sum::<u32>());
        (a.join().unwrap(), b.join().unwrap())
    });
    println!("-- scope : {a} + {b} = {}", a + b);

    // Plusieurs threads qui modifient chacun leur part : split_at_mut
    // découpe un emprunt mutable en deux, sans chevauchement.
    let mut prix = commandes.clone();
    let (debut, fin) = prix.split_at_mut(3);
    thread::scope(|s| {
        s.spawn(|| debut.iter_mut().for_each(|p| *p = *p * 9 / 10));
        s.spawn(|| fin.iter_mut().for_each(|p| *p = *p * 8 / 10));
    });
    println!("-- scope + split_at_mut : {prix:?}");
    println!(
        "-- threads matériels disponibles : {}",
        thread::available_parallelism().unwrap()
    );
}
