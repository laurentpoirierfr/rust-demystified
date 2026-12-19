//! VI.22.1 : le stock tenu par une seule tâche, un acteur.

use tokio::sync::{mpsc, oneshot};

enum Message {
    Reserver {
        quantite: u32,
        reponse: oneshot::Sender<bool>,
    },
    Stock {
        reponse: oneshot::Sender<u32>,
    },
}

/// La poignée que les clients clonent ; le stock lui-même n'est qu'à l'acteur.
#[derive(Clone)]
pub struct Entrepot {
    boite: mpsc::Sender<Message>,
}

impl Entrepot {
    /// Lance l'acteur, avec une boîte aux lettres de 32 messages.
    pub fn lancer(stock_initial: u32) -> Entrepot {
        let (boite, mut reception) = mpsc::channel(32);
        tokio::spawn(async move {
            let mut stock = stock_initial;
            while let Some(message) = reception.recv().await {
                match message {
                    Message::Reserver { quantite, reponse } => {
                        let accepte = quantite <= stock;
                        if accepte {
                            stock -= quantite;
                        }
                        let _ = reponse.send(accepte); // le client a pu partir
                    }
                    Message::Stock { reponse } => {
                        let _ = reponse.send(stock);
                    }
                }
            }
            // Toutes les poignées ont disparu : l'acteur s'arrête.
        });
        Entrepot { boite }
    }

    pub async fn reserver(&self, quantite: u32) -> bool {
        let (reponse, attente) = oneshot::channel();
        self.boite
            .send(Message::Reserver { quantite, reponse })
            .await
            .expect("acteur arrêté");
        attente.await.expect("acteur arrêté")
    }

    pub async fn stock(&self) -> u32 {
        let (reponse, attente) = oneshot::channel();
        self.boite
            .send(Message::Stock { reponse })
            .await
            .expect("acteur arrêté");
        attente.await.expect("acteur arrêté")
    }
}

#[cfg(test)]
mod tests {
    use super::Entrepot;

    #[tokio::test]
    async fn vingt_clients_dix_moulins() {
        let entrepot = Entrepot::lancer(10);
        let mut clients = Vec::new();
        for _ in 0..20 {
            let e = entrepot.clone();
            clients.push(tokio::spawn(async move { e.reserver(1).await }));
        }
        let mut reussis = 0;
        for c in clients {
            reussis += c.await.unwrap() as u32;
        }
        assert_eq!(reussis, 10);
        assert_eq!(entrepot.stock().await, 0);
    }
}
