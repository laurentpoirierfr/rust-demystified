//! 10 000 attentes de 100 ms : 10 000 threads, ou 10 000 tâches.
//!
//!     charge threads | charge taches

use asynchrone::memoire_max_kio;
use std::time::{Duration, Instant};

const N: usize = 10_000;
const ATTENTE: Duration = Duration::from_millis(100);

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    let avant = memoire_max_kio();
    let debut = Instant::now();
    if mode == "threads" {
        let fils: Vec<_> = (0..N)
            .map(|_| std::thread::spawn(|| std::thread::sleep(ATTENTE)))
            .collect();
        for f in fils {
            f.join().unwrap();
        }
    } else {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let mut taches = tokio::task::JoinSet::new();
            for _ in 0..N {
                taches.spawn(tokio::time::sleep(ATTENTE));
            }
            while taches.join_next().await.is_some() {}
        });
    }
    let duree = debut.elapsed();
    let apres = memoire_max_kio();
    println!(
        "   {N} {mode:<7} · {:>4} ms · mémoire max {:>6} Kio (+{} Kio)",
        duree.as_millis(),
        apres,
        apres - avant
    );
}
