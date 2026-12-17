//! Un appel bloquant dans une tâche arrête les autres tâches du même
//! thread. Un battement toutes les 100 ms le montre.
//!
//!     bloquer bloquant | spawn_blocking

use std::sync::Arc;
use std::time::Duration;
use tokio_boutique::Horloge;

fn calcul_lourd() -> u64 {
    // Un calcul synchrone de 350 ms, simulé par un sommeil bloquant.
    std::thread::sleep(Duration::from_millis(350));
    42
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    let h = Arc::new(Horloge::new());
    let horloge = Arc::clone(&h);
    let battement = tokio::spawn(async move {
        let mut intervalle = tokio::time::interval(Duration::from_millis(100));
        let mut ticks = Vec::new();
        for _ in 0..6 {
            intervalle.tick().await;
            ticks.push(horloge.ms());
        }
        ticks
    });
    tokio::time::sleep(Duration::from_millis(120)).await;
    let resultat = if mode == "bloquant" {
        calcul_lourd()
    } else {
        tokio::task::spawn_blocking(calcul_lourd).await.unwrap()
    };
    let ticks = battement.await.unwrap();
    println!("   {mode:<15} calcul {resultat} · battements à {ticks:?} ms");
}
