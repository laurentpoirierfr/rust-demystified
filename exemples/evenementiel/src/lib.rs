//! Chapitre V.12 : des services qui communiquent par événements, sur NATS
//! JetStream.

use async_nats::jetstream::{self, Context, stream};
use std::time::Duration;

/// L'adresse du serveur NATS (variable NATS, par défaut le port standard).
pub fn adresse() -> String {
    std::env::var("NATS").unwrap_or_else(|_| "nats://127.0.0.1:4222".into())
}

/// Se connecte, et recrée le flux `nom` à vide sur les sujets donnés.
pub async fn flux_neuf(
    nom: &str,
    sujets: &[&str],
) -> (async_nats::Client, Context, stream::Stream) {
    let client = async_nats::connect(adresse())
        .await
        .expect("connexion à NATS");
    let js = jetstream::new(client.clone());
    let _ = js.delete_stream(nom).await;
    let flux = js
        .create_stream(stream::Config {
            name: nom.into(),
            subjects: sujets.iter().map(|s| s.to_string()).collect(),
            duplicate_window: Duration::from_secs(120),
            ..Default::default()
        })
        .await
        .expect("création du flux");
    (client, js, flux)
}
