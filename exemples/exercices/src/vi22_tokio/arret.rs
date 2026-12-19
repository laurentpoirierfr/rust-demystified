//! VI.22.3 : arrêter le préparateur sans couper un colis en deux.

use std::time::Duration;
use tokio::sync::{mpsc, watch};
use tokio::time::sleep;

/// Le préparateur traite les commandes une par une. À l'arrêt, il finit
/// le colis en cours, puis s'arrête sans prendre le suivant. Il rend les
/// commandes terminées.
pub async fn preparateur(
    mut commandes: mpsc::Receiver<u32>,
    mut arret: watch::Receiver<bool>,
) -> Vec<u32> {
    let mut faites = Vec::new();
    loop {
        tokio::select! {
            // Vérifier l'arrêt en premier, si les deux sont prêts.
            biased;
            _ = arret.changed() => break,
            commande = commandes.recv() => {
                let Some(commande) = commande else { break };
                // Le colis lui-même n'est pas interrompu : il n'est pas dans le `select!`.
                sleep(Duration::from_millis(300)).await;
                faites.push(commande);
            }
        }
    }
    faites
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::{Instant, timeout};

    #[tokio::test(start_paused = true)]
    async fn finit_le_colis_en_cours() {
        let (envoi, commandes) = mpsc::channel(16);
        let (arreter, arret) = watch::channel(false);
        for n in 1..=10 {
            envoi.send(n).await.unwrap();
        }
        let tache = tokio::spawn(preparateur(commandes, arret));

        // L'arrêt est demandé à 700 ms, pendant le troisième colis (600 à 900 ms).
        sleep(Duration::from_millis(700)).await;
        let debut = Instant::now();
        arreter.send(true).unwrap();
        // Un délai de grâce : au-delà de 2 s, on abandonnerait la tâche.
        let faites = timeout(Duration::from_secs(2), tache)
            .await
            .expect("arrêt trop lent")
            .unwrap();
        assert_eq!(faites, [1, 2, 3]);
        assert_eq!(debut.elapsed(), Duration::from_millis(200));
    }

    #[tokio::test(start_paused = true)]
    async fn s_arrete_quand_la_file_est_fermee() {
        let (envoi, commandes) = mpsc::channel(4);
        let (_arreter, arret) = watch::channel(false);
        envoi.send(7).await.unwrap();
        drop(envoi);
        assert_eq!(preparateur(commandes, arret).await, [7]);
    }
}
