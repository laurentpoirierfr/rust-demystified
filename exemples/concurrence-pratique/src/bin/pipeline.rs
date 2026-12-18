//! Des canaux entre threads : plusieurs consommateurs, contre-pression,
//! et attente sur plusieurs canaux.

use concurrence_pratique::travail;
use crossbeam_channel::{bounded, select, select_biased, unbounded};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

const COMMANDES: u64 = 1_000_000;
const PREPARATEURS: usize = 4;

fn ms(d: Duration) -> String {
    format!("{:7.1} ms", d.as_secs_f64() * 1000.0)
}

/// Quatre préparateurs se partagent un récepteur std::sync::mpsc, derrière un Mutex.
fn std_mpsc_partage() -> (u64, Duration) {
    let (tx, rx) = mpsc::sync_channel::<u64>(1024);
    let rx = Arc::new(Mutex::new(rx));
    let debut = Instant::now();
    let total = thread::scope(|s| {
        let poignees: Vec<_> = (0..PREPARATEURS)
            .map(|_| {
                let rx = Arc::clone(&rx);
                s.spawn(move || {
                    let mut somme = 0u64;
                    loop {
                        // Le verrou n'est tenu que le temps de recevoir.
                        let recu = rx.lock().unwrap().recv();
                        match recu {
                            Ok(c) => somme ^= travail(c, 50),
                            Err(_) => return somme,
                        }
                    }
                })
            })
            .collect();
        for c in 0..COMMANDES {
            tx.send(c).unwrap();
        }
        drop(tx);
        poignees.into_iter().fold(0, |a, p| a ^ p.join().unwrap())
    });
    (total, debut.elapsed())
}

/// Les mêmes, chacun avec un clone du récepteur crossbeam : le canal est mpmc.
fn crossbeam_mpmc() -> (u64, Duration) {
    let (tx, rx) = bounded::<u64>(1024);
    let debut = Instant::now();
    let total = thread::scope(|s| {
        let poignees: Vec<_> = (0..PREPARATEURS)
            .map(|_| {
                let rx = rx.clone();
                s.spawn(move || rx.iter().fold(0u64, |somme, c| somme ^ travail(c, 50)))
            })
            .collect();
        for c in 0..COMMANDES {
            tx.send(c).unwrap();
        }
        drop(tx);
        poignees.into_iter().fold(0, |a, p| a ^ p.join().unwrap())
    });
    (total, debut.elapsed())
}

/// Un producteur rapide, un consommateur lent : combien de commandes attendent ?
fn contre_pression(capacite: Option<usize>) -> (usize, Duration) {
    let (tx, rx) = match capacite {
        Some(c) => bounded::<u64>(c),
        None => unbounded::<u64>(),
    };
    let n = 20_000;
    thread::scope(|s| {
        let producteur = s.spawn(move || {
            let debut = Instant::now();
            let mut pic = 0;
            for c in 0..n {
                tx.send(c).unwrap();
                pic = pic.max(tx.len());
            }
            (pic, debut.elapsed())
        });
        for c in rx.iter() {
            travail(c, 20_000);
        }
        producteur.join().unwrap()
    })
}

fn main() {
    println!("-- {COMMANDES} commandes, {PREPARATEURS} préparateurs");
    let (a, t) = std_mpsc_partage();
    println!("   std::sync::mpsc + Arc<Mutex<Receiver>>  {}", ms(t));
    let (b, t) = crossbeam_mpmc();
    println!("   crossbeam_channel::bounded, rx.clone()  {}", ms(t));
    assert_eq!(a, b);

    println!("-- contre-pression : 20 000 commandes, un consommateur lent");
    for capacite in [Some(64), None] {
        let (pic, t) = contre_pression(capacite);
        let nom = capacite.map_or("unbounded".to_string(), |c| format!("bounded({c})"));
        println!(
            "   {nom:<12} au plus {pic:>5} en attente ; producteur terminé en {}",
            ms(t)
        );
    }

    println!("-- select! : 1 000 urgentes et 1 000 normales en attente, 1 000 réceptions");
    let remplis = || {
        let (tx_urgent, urgent) = unbounded::<u32>();
        let (tx_normal, normal) = unbounded::<u32>();
        for i in 0..1000 {
            tx_urgent.send(i).unwrap();
            tx_normal.send(i).unwrap();
        }
        (urgent, normal)
    };
    let (urgent, normal) = remplis();
    let mut urgentes = 0;
    for _ in 0..1000 {
        select! {
            recv(urgent) -> _ => urgentes += 1,
            recv(normal) -> _ => {}
        }
    }
    println!(
        "   select!        : environ {} % d'urgentes (au hasard)",
        (urgentes + 50) / 100 * 10
    );
    let (urgent, normal) = remplis();
    let mut urgentes = 0;
    for _ in 0..1000 {
        select_biased! {
            recv(urgent) -> _ => urgentes += 1,
            recv(normal) -> _ => {}
        }
    }
    println!("   select_biased! : {urgentes} urgentes sur 1 000 (la première branche prête gagne)");
    let delai = crossbeam_channel::after(Duration::from_millis(50));
    let (_tx, vide) = unbounded::<u32>();
    let debut = Instant::now();
    select! {
        recv(vide) -> _ => println!("   reçu ?"),
        recv(delai) -> _ => println!("   rien en 50 ms : délai atteint après {:.0} ms", debut.elapsed().as_secs_f64() * 1000.0),
    }
}
