//! Ce que garantit NATS de base, et ce qu'ajoute JetStream.

use async_nats::jetstream::consumer::{AckPolicy, pull};
use async_nats::jetstream::message::PublishMessage;
use evenementiel::{adresse, flux_neuf};
use futures_util::StreamExt;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    println!("-- NATS de base : 3 messages publiés, un abonné présent, un abonné arrivé après");
    let client = async_nats::connect(adresse()).await?;
    let mut present = client.subscribe("vitrine.consultee").await?;
    for r in ["CAF-0042", "FIL-0007", "THE-0001"] {
        client.publish("vitrine.consultee", r.into()).await?;
    }
    client.flush().await?;
    let mut retardataire = client.subscribe("vitrine.consultee").await?;
    let mut recus = 0;
    while let Ok(Some(_)) = tokio::time::timeout(Duration::from_millis(200), present.next()).await {
        recus += 1;
    }
    let tardifs = match tokio::time::timeout(Duration::from_millis(200), retardataire.next()).await
    {
        Ok(Some(_)) => 1,
        _ => 0,
    };
    println!("   abonné présent : {recus} reçus ; abonné arrivé après : {tardifs} reçu");

    println!("-- JetStream : les mêmes 3 messages, gardés dans un flux");
    let (_, js, flux) = flux_neuf("COMMANDES", &["commandes.>"]).await;
    for (i, r) in ["CAF-0042", "FIL-0007", "THE-0001"].iter().enumerate() {
        let accuse = js
            .publish(format!("commandes.{}.creee", 1001 + i), (*r).into())
            .await?
            .await?;
        println!(
            "   publié, accusé de réception : séquence {}",
            accuse.sequence
        );
    }
    let facturation = flux
        .create_consumer(pull::Config {
            durable_name: Some("facturation".into()),
            ack_policy: AckPolicy::Explicit,
            ack_wait: Duration::from_secs(1),
            ..Default::default()
        })
        .await?;
    let mut messages = facturation.messages().await?;
    for _ in 0..3 {
        let m = messages.next().await.unwrap()?;
        println!(
            "   consommateur créé après coup : {} {:?}",
            m.subject,
            std::str::from_utf8(&m.payload)?
        );
        m.ack().await?;
    }

    println!("-- un message reçu mais jamais acquitté (le consommateur plante)");
    js.publish("commandes.1004.creee", "BOU-0003".into())
        .await?
        .await?;
    let m = messages.next().await.unwrap()?;
    println!(
        "   livraison n° {} de {}, pas d'acquittement",
        m.info()?.delivered,
        m.subject
    );
    drop(m);
    let m = messages.next().await.unwrap()?;
    println!(
        "   livraison n° {} de {}, après le délai d'acquittement (1 s)",
        m.info()?.delivered,
        m.subject
    );
    m.ack().await?;

    println!(
        "-- publier deux fois avec le même Nats-Msg-Id (une nouvelle tentative après un accusé perdu)"
    );
    for _ in 0..2 {
        let publication = PublishMessage::build()
            .payload("BAL-0001".into())
            .message_id("commande-1005");
        let accuse = js
            .send_publish("commandes.1005.creee", publication)
            .await?
            .await?;
        println!(
            "   séquence {}, doublon : {}",
            accuse.sequence, accuse.duplicate
        );
    }
    let info = js
        .get_stream("COMMANDES")
        .await?
        .info()
        .await?
        .state
        .messages;
    println!("   messages dans le flux : {info}");
    Ok(())
}
