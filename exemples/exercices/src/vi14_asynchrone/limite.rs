//! VI.14.3 : interroger le fournisseur, trois requêtes à la fois au plus.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio::time::sleep;

/// Le nombre de requêtes en cours, et le maximum atteint.
#[derive(Default)]
pub struct Compteurs {
    en_cours: AtomicUsize,
    pub maximum: AtomicUsize,
}

async fn demander_prix(reference: u32, c: &Compteurs) -> (u32, u64) {
    let n = c.en_cours.fetch_add(1, Ordering::SeqCst) + 1;
    c.maximum.fetch_max(n, Ordering::SeqCst);
    sleep(Duration::from_millis(100)).await;
    c.en_cours.fetch_sub(1, Ordering::SeqCst);
    (reference, 1000 + reference as u64)
}

/// Les prix de toutes les références, sans jamais dépasser `simultanees`
/// requêtes en cours. Rendus triés par référence.
pub async fn tarifs(
    references: Vec<u32>,
    simultanees: usize,
    c: Arc<Compteurs>,
) -> Vec<(u32, u64)> {
    let jetons = Arc::new(Semaphore::new(simultanees));
    let mut taches = JoinSet::new();
    for r in references {
        let (jetons, c) = (Arc::clone(&jetons), Arc::clone(&c));
        taches.spawn(async move {
            let _jeton = jetons.acquire().await.expect("sémaphore fermé");
            demander_prix(r, &c).await
        });
    }
    let mut prix = taches.join_all().await;
    prix.sort();
    prix
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::Instant;

    #[tokio::test(start_paused = true)]
    async fn jamais_plus_de_trois() {
        let c = Arc::new(Compteurs::default());
        let debut = Instant::now();
        let prix = tarifs((1..=10).collect(), 3, Arc::clone(&c)).await;
        assert_eq!(prix.len(), 10);
        assert_eq!(prix[0], (1, 1001));
        assert_eq!(c.maximum.load(Ordering::SeqCst), 3);
        // 10 requêtes, 3 par 3, de 100 ms : 4 vagues.
        assert_eq!(debut.elapsed(), Duration::from_millis(400));
    }
}
