//! Chapitre V.11 : le suivi des commandes en direct, poussé vers le
//! navigateur par Server-Sent Events et par WebSocket.

use axum::Router;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::http::HeaderMap;
use axum::response::Response;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::get;
use futures_util::stream::{self, Stream, StreamExt};
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};
use std::convert::Infallible;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::wrappers::errors::BroadcastStreamRecvError;

/// Un changement de statut d'une commande.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Evenement {
    pub id: u64,
    pub commande: u32,
    pub statut: String,
}

/// Les événements récents (pour les reconnexions) et le canal de diffusion.
pub struct Suivi {
    historique: Mutex<VecDeque<Evenement>>,
    diffusion: broadcast::Sender<Evenement>,
}

impl Suivi {
    pub fn new(capacite: usize) -> Arc<Self> {
        Arc::new(Suivi {
            historique: Mutex::new(VecDeque::new()),
            diffusion: broadcast::channel(capacite).0,
        })
    }

    /// Enregistre un événement et le diffuse à tous les abonnés.
    pub fn publier(&self, commande: u32, statut: &str) -> u64 {
        let mut historique = self.historique.lock().unwrap();
        let id = historique.back().map_or(1, |e| e.id + 1);
        let evenement = Evenement {
            id,
            commande,
            statut: statut.into(),
        };
        historique.push_back(evenement.clone());
        if historique.len() > 100 {
            historique.pop_front();
        }
        let _ = self.diffusion.send(evenement);
        id
    }

    /// Les événements après `id`, et un abonnement pour la suite. Les deux sont
    /// pris sous le même verrou : aucun événement ne peut tomber entre les deux.
    fn reprendre(&self, apres: u64) -> (Vec<Evenement>, broadcast::Receiver<Evenement>) {
        let historique = self.historique.lock().unwrap();
        let manques = historique
            .iter()
            .filter(|e| e.id > apres)
            .cloned()
            .collect();
        (manques, self.diffusion.subscribe())
    }
}

fn vers_sse(e: &Evenement) -> Event {
    Event::default()
        .id(e.id.to_string())
        .event("statut")
        .json_data(e)
        .unwrap()
}

/// GET /evenements : un flux SSE, repris après `Last-Event-ID` s'il est fourni.
async fn evenements(
    State(suivi): State<Arc<Suivi>>,
    entetes: HeaderMap,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let apres = entetes
        .get("last-event-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let (manques, abonnement) = suivi.reprendre(apres);
    let rattrapage = stream::iter(manques.into_iter().map(|e| Ok(vers_sse(&e))));
    let direct = BroadcastStream::new(abonnement).map(|r| {
        Ok(match r {
            Ok(e) => vers_sse(&e),
            // Le client a pris trop de retard : il doit recharger l'état complet.
            Err(BroadcastStreamRecvError::Lagged(n)) => Event::default()
                .event("resynchroniser")
                .data(format!("{n} événements perdus")),
        })
    });
    Sse::new(rattrapage.chain(direct))
        .keep_alive(KeepAlive::new().interval(Duration::from_secs(15)))
}

/// Ce qu'un client WebSocket peut demander.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Demande {
    Suivre(u32),
    Oublier(u32),
}

/// GET /ws : une connexion WebSocket ; le client choisit les commandes suivies.
async fn ws(State(suivi): State<Arc<Suivi>>, montee: WebSocketUpgrade) -> Response {
    montee.on_upgrade(move |socket| session(socket, suivi))
}

async fn session(mut socket: WebSocket, suivi: Arc<Suivi>) {
    let mut abonnement = suivi.diffusion.subscribe();
    let mut suivies = HashSet::new();
    loop {
        tokio::select! {
            recu = socket.recv() => match recu {
                Some(Ok(Message::Text(texte))) => match serde_json::from_str::<Demande>(&texte) {
                    Ok(Demande::Suivre(c)) => { suivies.insert(c); }
                    Ok(Demande::Oublier(c)) => { suivies.remove(&c); }
                    Err(e) => {
                        let _ = socket.send(Message::Text(format!("demande invalide : {e}").into())).await;
                    }
                },
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => return,
                Some(Ok(_)) => {} // ping, pong et binaire : rien à faire
            },
            evenement = abonnement.recv() => match evenement {
                Ok(e) if suivies.contains(&e.commande) => {
                    if socket.send(Message::Text(serde_json::to_string(&e).unwrap().into())).await.is_err() {
                        return;
                    }
                }
                Ok(_) => {}
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    let _ = socket.send(Message::Text(format!("resynchroniser : {n} événements perdus").into())).await;
                }
                Err(broadcast::error::RecvError::Closed) => return,
            },
        }
    }
}

pub fn routeur(suivi: Arc<Suivi>) -> Router {
    Router::new()
        .route("/evenements", get(evenements))
        .route("/ws", get(ws))
        .with_state(suivi)
}

/// Démarre le serveur sur un port libre, et rend son adresse.
pub async fn demarrer(suivi: Arc<Suivi>) -> std::net::SocketAddr {
    let ecouteur = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let adresse = ecouteur.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(ecouteur, routeur(suivi)).await.unwrap() });
    adresse
}
