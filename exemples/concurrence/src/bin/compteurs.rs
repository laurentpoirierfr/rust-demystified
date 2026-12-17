//! Compter 8 millions de ventes avec 8 threads : Mutex, atomique, canal,
//! compteurs locaux. Meilleur de 5 passages.

use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, mpsc};
use std::thread;
use std::time::Instant;

const THREADS: u64 = 8;
const VENTES: u64 = 1_000_000; // par thread

fn mutex() -> u64 {
    let total = Mutex::new(0_u64);
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                for v in 0..VENTES {
                    *total.lock().unwrap() += black_box(v) % 7;
                }
            });
        }
    });
    total.into_inner().unwrap()
}

fn atomique() -> u64 {
    let total = AtomicU64::new(0);
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                for v in 0..VENTES {
                    total.fetch_add(black_box(v) % 7, Ordering::Relaxed);
                }
            });
        }
    });
    total.into_inner()
}

fn canal() -> u64 {
    let (envoi, reception) = mpsc::channel();
    thread::scope(|s| {
        for _ in 0..THREADS {
            let envoi = envoi.clone();
            s.spawn(move || {
                for v in 0..VENTES {
                    envoi.send(black_box(v) % 7).unwrap();
                }
            });
        }
        drop(envoi);
        reception.iter().sum()
    })
}

fn local() -> u64 {
    thread::scope(|s| {
        let parts: Vec<_> = (0..THREADS)
            .map(|_| s.spawn(|| (0..VENTES).map(|v| black_box(v) % 7).sum::<u64>()))
            .collect();
        parts.into_iter().map(|p| p.join().unwrap()).sum()
    })
}

fn mesure(nom: &str, f: fn() -> u64) {
    let mut meilleur = f64::MAX;
    let mut total = 0;
    for _ in 0..5 {
        let debut = Instant::now();
        total = f();
        meilleur = meilleur.min(debut.elapsed().as_secs_f64());
    }
    println!("   {nom:<28} total {total} · {:>7.1} ms", meilleur * 1e3);
}

fn main() {
    println!("-- {THREADS} threads × {VENTES} ventes");
    mesure("Mutex<u64>", mutex);
    mesure("AtomicU64", atomique);
    mesure("canal mpsc", canal);
    mesure("compteurs locaux, puis somme", local);
}
