//! Arrêt propre : sur SIGINT ou SIGTERM, ne plus accepter de commandes,
//! finir celles en cours, puis s'arrêter ; au-delà d'un délai, abandonner.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use tokio::signal::unix::{SignalKind, signal};
use tokio_boutique::Horloge;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

#[tokio::main]
async fn main() {
    let duree_preparation: u64 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(200);
    let h = Arc::new(Horloge::new());
    let arret = CancellationToken::new();
    let suivi = TaskTracker::new();
    let terminees = Arc::new(AtomicU32::new(0));
    println!(
        "   {} ms : démarrage, préparation {duree_preparation} ms",
        h.ms()
    );

    // L'accueil des commandes : une nouvelle toutes les 50 ms.
    let accueil = {
        let (arret, suivi, h, terminees) =
            (arret.clone(), suivi.clone(), h.clone(), terminees.clone());
        tokio::spawn(async move {
            let mut numero = 0;
            let mut intervalle = tokio::time::interval(Duration::from_millis(50));
            loop {
                tokio::select! {
                    _ = arret.cancelled() => break,
                    _ = intervalle.tick() => {
                        numero += 1;
                        let terminees = terminees.clone();
                        suivi.spawn(async move {
                            tokio::time::sleep(Duration::from_millis(duree_preparation)).await;
                            terminees.fetch_add(1, Ordering::Relaxed);
                        });
                    }
                }
            }
            println!("   {} ms : accueil fermé après {numero} commandes", h.ms());
            numero
        })
    };

    let mut sigterm = signal(SignalKind::terminate()).unwrap();
    tokio::select! {
        _ = tokio::signal::ctrl_c() => println!("   {} ms : SIGINT reçu", h.ms()),
        _ = sigterm.recv() => println!("   {} ms : SIGTERM reçu", h.ms()),
    }
    arret.cancel();
    let acceptees = accueil.await.unwrap();
    suivi.close();
    let en_cours = suivi.len();
    println!(
        "   {} ms : {en_cours} commandes en préparation, attente (1 s au plus)",
        h.ms()
    );
    match tokio::time::timeout(Duration::from_secs(1), suivi.wait()).await {
        Ok(()) => println!(
            "   {} ms : arrêt propre, {}/{acceptees} commandes terminées",
            h.ms(),
            terminees.load(Ordering::Relaxed)
        ),
        Err(_) => println!(
            "   {} ms : délai dépassé, arrêt forcé, {}/{acceptees} commandes terminées",
            h.ms(),
            terminees.load(Ordering::Relaxed)
        ),
    }
}
