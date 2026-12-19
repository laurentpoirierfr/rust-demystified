//! VI.22.2 : la remise du jour, diffusée à toutes les caisses par `watch`.

use tokio::sync::watch;

/// Une caisse : elle lit toujours la dernière remise publiée.
pub struct Caisse {
    remise: watch::Receiver<u32>,
}

impl Caisse {
    pub fn new(remise: watch::Receiver<u32>) -> Self {
        Caisse { remise }
    }

    /// Le prix remisé avec la remise en vigueur, sans attendre.
    pub fn prix(&self, centimes: u64) -> u64 {
        let pourcent = *self.remise.borrow() as u64;
        centimes - centimes * pourcent / 100
    }

    /// Attend la prochaine remise publiée et la rend ; `None` si le
    /// publicateur a disparu.
    pub async fn prochaine_remise(&mut self) -> Option<u32> {
        self.remise.changed().await.ok()?;
        Some(*self.remise.borrow_and_update())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn la_derniere_valeur_seulement() {
        let (publier, recevoir) = watch::channel(0);
        let mut caisse = Caisse::new(recevoir.clone());
        let autre = Caisse::new(recevoir);
        assert_eq!(caisse.prix(3490), 3490);

        // Trois publications avant que la caisse ne regarde : `watch` ne
        // garde que la dernière, contrairement à un canal `mpsc`.
        for remise in [10, 15, 20] {
            publier.send(remise).unwrap();
        }
        assert_eq!(caisse.prochaine_remise().await, Some(20));
        assert_eq!((caisse.prix(3490), autre.prix(3490)), (2792, 2792));

        drop(publier);
        assert_eq!(caisse.prochaine_remise().await, None);
    }
}
