//! Une livraison « au moins une fois » : le même événement peut arriver deux
//! fois. Un consommateur naïf le compte deux fois ; un consommateur idempotent,
//! une seule.

use async_nats::jetstream::consumer::pull;
use async_nats::jetstream::message::PublishMessage;
use evenementiel::flux_neuf;
use futures_util::StreamExt;
use std::collections::HashSet;
use std::time::Duration;

/// La base du service de stock : le stock, et les événements déjà traités.
/// Les deux sont modifiés ensemble, comme dans une même transaction.
#[derive(Default)]
struct Base {
    disponible: u32,
    traites: HashSet<String>,
}

async fn consommer(nom: &str, idempotent: bool) {
    let (_, js, flux) = flux_neuf("STOCK", &["stock.>"]).await;
    let publication = PublishMessage::build()
        .payload("10".into())
        .message_id("commande-1003-reserver");
    js.send_publish("stock.reserver", publication)
        .await
        .unwrap()
        .await
        .unwrap();
    let consommateur = flux
        .create_consumer(pull::Config {
            durable_name: Some("stock".into()),
            ack_wait: Duration::from_millis(500),
            ..Default::default()
        })
        .await
        .unwrap();
    let mut messages = consommateur.messages().await.unwrap();
    let mut base = Base {
        disponible: 500,
        ..Default::default()
    };
    println!("-- consommateur {nom}, stock initial {}", base.disponible);
    for livraison in 1..=2 {
        let m = messages.next().await.unwrap().unwrap();
        let id = m
            .headers
            .as_ref()
            .and_then(|h| h.get("Nats-Msg-Id"))
            .unwrap()
            .to_string();
        let quantite: u32 = std::str::from_utf8(&m.payload).unwrap().parse().unwrap();
        if idempotent && !base.traites.insert(id.clone()) {
            println!("   livraison {livraison} de {id} : déjà traité, ignoré");
        } else {
            base.disponible -= quantite;
            println!(
                "   livraison {livraison} de {id} : {quantite} réservés, stock {}",
                base.disponible
            );
        }
        if livraison == 1 {
            println!("   … le service s'arrête avant d'acquitter ; JetStream relivre après 500 ms");
        } else {
            m.ack().await.unwrap();
        }
    }
    println!("   stock final : {} (attendu : 490)", base.disponible);
}

#[tokio::main]
async fn main() {
    consommer("naïf", false).await;
    consommer("idempotent", true).await;
}
