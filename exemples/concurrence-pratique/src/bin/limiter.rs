//! Limiter les appels simultanés à un service externe avec un sémaphore Tokio.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

const PAIEMENTS: usize = 100;

/// Le prestataire de paiement simulé : 10 ms par paiement, et pas plus de
/// 8 paiements à la fois par client ; au-delà, il répond 429.
#[derive(Default)]
struct Prestataire {
    en_cours: AtomicUsize,
    pic: AtomicUsize,
}

impl Prestataire {
    async fn payer(&self) -> Result<(), u16> {
        let n = self.en_cours.fetch_add(1, Ordering::SeqCst) + 1;
        if n > 8 {
            self.en_cours.fetch_sub(1, Ordering::SeqCst);
            return Err(429);
        }
        self.pic.fetch_max(n, Ordering::SeqCst);
        tokio::time::sleep(Duration::from_millis(10)).await;
        self.en_cours.fetch_sub(1, Ordering::SeqCst);
        Ok(())
    }
}

struct Bilan {
    refus: usize,
    pic: usize,
    taches: usize,
    duree: Duration,
}

fn affiche(nom: &str, b: &Bilan) {
    println!(
        "   {nom:<34} {:>5} {:>11} {:>16} {:>7.0} ms",
        b.refus,
        b.pic,
        b.taches,
        b.duree.as_secs_f64() * 1000.0
    );
}

async fn sequentiel() -> Bilan {
    let p = Prestataire::default();
    let debut = Instant::now();
    let mut refus = 0;
    for _ in 0..PAIEMENTS {
        if p.payer().await.is_err() {
            refus += 1;
        }
    }
    Bilan {
        refus,
        pic: p.pic.into_inner(),
        taches: 0,
        duree: debut.elapsed(),
    }
}

/// Une tâche par paiement. Avec `limite`, chaque tâche attend un jeton du
/// sémaphore ; `avant` dit si le jeton est pris avant de créer la tâche.
async fn en_parallele(limite: Option<usize>, avant: bool) -> Bilan {
    let p = Arc::new(Prestataire::default());
    let jetons = Arc::new(Semaphore::new(limite.unwrap_or(Semaphore::MAX_PERMITS)));
    let vivantes = Arc::new(AtomicUsize::new(0));
    let pic_taches = Arc::new(AtomicUsize::new(0));
    let debut = Instant::now();
    let mut taches = JoinSet::new();
    for _ in 0..PAIEMENTS {
        let jeton_avant = if avant {
            Some(Arc::clone(&jetons).acquire_owned().await.unwrap())
        } else {
            None
        };
        let (p, jetons, vivantes, pic_taches) = (
            Arc::clone(&p),
            Arc::clone(&jetons),
            Arc::clone(&vivantes),
            Arc::clone(&pic_taches),
        );
        taches.spawn(async move {
            let n = vivantes.fetch_add(1, Ordering::SeqCst) + 1;
            pic_taches.fetch_max(n, Ordering::SeqCst);
            let _jeton = match jeton_avant {
                Some(j) => j,
                None => jetons.acquire_owned().await.unwrap(),
            };
            let r = p.payer().await;
            vivantes.fetch_sub(1, Ordering::SeqCst);
            r
        });
    }
    let mut refus = 0;
    while let Some(r) = taches.join_next().await {
        if r.unwrap().is_err() {
            refus += 1;
        }
    }
    Bilan {
        refus,
        pic: p.pic.load(Ordering::SeqCst),
        taches: pic_taches.load(Ordering::SeqCst),
        duree: debut.elapsed(),
    }
}

#[tokio::main]
async fn main() {
    println!(
        "-- {PAIEMENTS} paiements ; le prestataire : 10 ms chacun, 8 à la fois au plus, sinon 429"
    );
    println!(
        "   {:<34} {:>5} {:>11} {:>16} {:>10}",
        "stratégie", "refus", "simultanés", "tâches vivantes", "durée"
    );
    affiche("un par un", &sequentiel().await);
    affiche("tous en même temps", &en_parallele(None, false).await);
    affiche(
        "Semaphore(8), jeton dans la tâche",
        &en_parallele(Some(8), false).await,
    );
    affiche(
        "Semaphore(8), jeton avant spawn",
        &en_parallele(Some(8), true).await,
    );
    affiche(
        "Semaphore(12), jeton avant spawn",
        &en_parallele(Some(12), true).await,
    );
}
