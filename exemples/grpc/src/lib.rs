//! Chapitre V.10 : le service de stock en gRPC.

use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Mutex;
use std::time::Duration;
use stock::stock_server::Stock;
use stock::{Bilan, ConsulterRequete, Niveau, Reservation, SuivreRequete};
use tokio::sync::{broadcast, mpsc};
use tokio_stream::Stream;
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status, Streaming};

/// Le code généré depuis `proto/boutique/stock/v1/stock.proto`.
pub mod stock {
    tonic::include_proto!("boutique.stock.v1");
}

/// Le service : le stock en mémoire, et un canal qui annonce chaque changement.
pub struct ServiceStock {
    produits: Mutex<HashMap<String, (u32, u64)>>,
    changements: broadcast::Sender<Niveau>,
}

impl ServiceStock {
    pub fn new(produits: &[(&str, u32, u64)]) -> Self {
        let produits = produits
            .iter()
            .map(|(r, d, p)| (r.to_string(), (*d, *p)))
            .collect();
        ServiceStock {
            produits: Mutex::new(produits),
            changements: broadcast::channel(64).0,
        }
    }

    fn niveau(&self, reference: &str) -> Option<Niveau> {
        let produits = self.produits.lock().unwrap();
        let (disponible, prix_centimes) = *produits.get(reference)?;
        Some(Niveau {
            reference: reference.into(),
            disponible,
            prix_centimes,
        })
    }
}

#[tonic::async_trait]
impl Stock for ServiceStock {
    async fn consulter(
        &self,
        requete: Request<ConsulterRequete>,
    ) -> Result<Response<Niveau>, Status> {
        let reference = requete.into_inner().reference;
        if reference.is_empty() {
            return Err(Status::invalid_argument("référence vide"));
        }
        if reference == "LENT-0001" {
            // Une base lente, pour la démonstration des délais.
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
        self.niveau(&reference)
            .map(Response::new)
            .ok_or_else(|| Status::not_found(format!("produit {reference} inconnu")))
    }

    type SuivreStream = Pin<Box<dyn Stream<Item = Result<Niveau, Status>> + Send>>;

    async fn suivre(
        &self,
        requete: Request<SuivreRequete>,
    ) -> Result<Response<Self::SuivreStream>, Status> {
        let references = requete.into_inner().references;
        let mut changements = self.changements.subscribe();
        let actuels: Vec<Niveau> = references.iter().filter_map(|r| self.niveau(r)).collect();
        let (envoi, reception) = mpsc::channel(16);
        tokio::spawn(async move {
            for n in actuels {
                if envoi.send(Ok(n)).await.is_err() {
                    return;
                }
            }
            while let Ok(n) = changements.recv().await {
                if references.contains(&n.reference) && envoi.send(Ok(n)).await.is_err() {
                    return; // le client est parti
                }
            }
        });
        Ok(Response::new(Box::pin(ReceiverStream::new(reception))))
    }

    async fn reserver(
        &self,
        requete: Request<Streaming<Reservation>>,
    ) -> Result<Response<Bilan>, Status> {
        let mut flux = requete.into_inner();
        let mut bilan = Bilan::default();
        while let Some(reservation) = flux.message().await? {
            let nouveau = {
                let mut produits = self.produits.lock().unwrap();
                match produits.get_mut(&reservation.reference) {
                    Some((disponible, prix)) if *disponible >= reservation.quantite => {
                        *disponible -= reservation.quantite;
                        Some(Niveau {
                            reference: reservation.reference.clone(),
                            disponible: *disponible,
                            prix_centimes: *prix,
                        })
                    }
                    _ => None,
                }
            };
            match nouveau {
                Some(n) => {
                    bilan.acceptees += 1;
                    let _ = self.changements.send(n);
                }
                None => bilan.refusees += 1,
            }
        }
        Ok(Response::new(bilan))
    }
}
