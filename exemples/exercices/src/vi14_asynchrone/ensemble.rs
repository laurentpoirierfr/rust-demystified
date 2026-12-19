//! VI.14.1 : la fiche produit, trois appels lancés ensemble.

use std::time::Duration;
use tokio::time::sleep;

async fn prix(reference: &str) -> u64 {
    sleep(Duration::from_millis(300)).await; // le service des prix
    if reference == "CAF-0042" { 3490 } else { 0 }
}

async fn stock(_reference: &str) -> u32 {
    sleep(Duration::from_millis(200)).await; // l'entrepôt
    7
}

async fn note(_reference: &str) -> f32 {
    sleep(Duration::from_millis(500)).await; // les avis clients
    4.6
}

/// Les trois informations de la fiche, attendues ensemble.
pub async fn fiche(reference: &str) -> (u64, u32, f32) {
    tokio::join!(prix(reference), stock(reference), note(reference))
}

/// La même fiche, un appel après l'autre.
pub async fn fiche_en_sequence(reference: &str) -> (u64, u32, f32) {
    (
        prix(reference).await,
        stock(reference).await,
        note(reference).await,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::Instant;

    // Le temps est simulé (`start_paused`) : les durées sont exactes, et le
    // test ne dort pas vraiment.
    #[tokio::test(start_paused = true)]
    async fn le_plus_long_et_non_la_somme() {
        let debut = Instant::now();
        assert_eq!(fiche("CAF-0042").await, (3490, 7, 4.6));
        assert_eq!(debut.elapsed(), Duration::from_millis(500));

        let debut = Instant::now();
        fiche_en_sequence("CAF-0042").await;
        assert_eq!(debut.elapsed(), Duration::from_millis(1000));
    }
}
