---
title: "VI.22.1 Le stock tenu par un acteur"
weight: 1
---

# VI.22.1 Le stock tenu par un acteur

*Reprend le chapitre [III.5 Tokio](../../../../bibliotheque/tokio/) · `mpsc` borné, `oneshot`, poignée clonable*

## L'énoncé

Écrire `Entrepot::lancer(stock_initial)`, qui lance une tâche propriétaire du stock et rend une poignée clonable, et ses méthodes `reserver(quantite) -> bool` et `stock() -> u32`. Vingt clients simultanés se disputent dix moulins : il doit y avoir exactement dix réservations acceptées.

## Les tests à faire passer

Ils sont dans [`src/vi22_tokio/acteur.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi22_tokio/acteur.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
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
```

{{% details title="Un indice" %}}
Chaque message contient un `oneshot::Sender` pour la réponse. La boucle `while let Some(m) = reception.recv().await` s'arrête quand toutes les poignées ont été libérées.
{{% /details %}}

{{% details title="La solution" %}}
```rust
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
```

Le stock n'est accessible qu'à l'acteur : aucune autre tâche ne peut le lire ou l'écrire, et les réservations sont traitées une par une, dans l'ordre d'arrivée. La course du dernier moulin (exercice VI.13.2) disparaît sans verrou. Le canal borné à 32 messages fait attendre les clients quand l'acteur prend du retard, au lieu de laisser la file grossir sans limite. `let _ = reponse.send(…)` ignore volontairement l'erreur d'un client parti avant la réponse : ce n'est pas l'affaire de l'acteur. Quand la dernière poignée disparaît, `recv` rend `None`, et l'acteur s'arrête de lui-même.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi22_tokio::acteur::
   test vi22_tokio::acteur::tests::vingt_clients_dix_moulins ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
