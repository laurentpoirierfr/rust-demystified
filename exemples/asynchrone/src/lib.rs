//! Chapitre II.14 : mille e-mails de confirmation.

use std::time::Duration;

/// Le temps de réponse du serveur de messagerie simulé.
pub const LATENCE: Duration = Duration::from_millis(20);

/// Envoie un e-mail : attend la réponse du serveur sans occuper de thread.
pub async fn envoyer(commande: u32) -> Result<u32, String> {
    tokio::time::sleep(LATENCE).await;
    if commande.is_multiple_of(250) {
        Err(format!("commande {commande} : adresse refusée"))
    } else {
        Ok(commande)
    }
}

/// Lit la mémoire résidente maximale du processus, en Kio (Linux).
pub fn memoire_max_kio() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmHWM:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|n| n.parse().ok())
        })
        .unwrap_or(0)
}
