//! VI.14.2 : le paiement qui ne répond pas, et le délai.

use std::time::Duration;
use tokio::time::{sleep, timeout};

/// Pourquoi le paiement n'a pas abouti.
#[derive(Debug, PartialEq)]
pub enum ErreurPaiement {
    Refuse,
    DelaiDepasse,
}

/// Le prestataire de paiement : il répond en `latence`, et refuse les montants nuls.
async fn prestataire(montant_centimes: u64, latence: Duration) -> Result<String, ErreurPaiement> {
    sleep(latence).await;
    if montant_centimes == 0 {
        Err(ErreurPaiement::Refuse)
    } else {
        Ok(format!("AUT-{montant_centimes}"))
    }
}

/// Le paiement, abandonné s'il ne répond pas en deux secondes.
pub async fn payer(montant_centimes: u64, latence: Duration) -> Result<String, ErreurPaiement> {
    timeout(
        Duration::from_secs(2),
        prestataire(montant_centimes, latence),
    )
    .await
    .map_err(|_| ErreurPaiement::DelaiDepasse)?
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::Instant;

    #[tokio::test(start_paused = true)]
    async fn dans_les_temps() {
        assert_eq!(
            payer(3490, Duration::from_millis(800)).await,
            Ok("AUT-3490".into())
        );
        assert_eq!(
            payer(0, Duration::from_millis(800)).await,
            Err(ErreurPaiement::Refuse)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn trop_lent() {
        let debut = Instant::now();
        assert_eq!(
            payer(3490, Duration::from_secs(30)).await,
            Err(ErreurPaiement::DelaiDepasse)
        );
        // On a attendu deux secondes, pas trente.
        assert_eq!(debut.elapsed(), Duration::from_secs(2));
    }
}
