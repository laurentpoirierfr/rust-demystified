//! Un client WebSocket qui choisit, pendant la connexion, les commandes suivies.

use futures_util::{SinkExt, StreamExt};
use std::time::Duration;
use temps_reel::{Suivi, demarrer};
use tokio_tungstenite::tungstenite::Message;

#[tokio::main]
async fn main() {
    let suivi = Suivi::new(16);
    let adresse = demarrer(suivi.clone()).await;
    let (mut ws, reponse) = tokio_tungstenite::connect_async(format!("ws://{adresse}/ws"))
        .await
        .unwrap();
    println!(
        "-- GET /ws : {} ({:?})",
        reponse.status(),
        reponse.headers()["upgrade"]
    );

    let mut envoyer = async |texte: &str| {
        println!("   → {texte}");
        ws.send(Message::text(texte)).await.unwrap();
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    envoyer(r#"{"suivre":1001}"#).await;
    suivi.publier(1001, "payée");
    suivi.publier(1002, "payée");
    envoyer(r#"{"suivre":1002}"#).await;
    suivi.publier(1002, "préparée");
    envoyer(r#"{"oublier":1001}"#).await;
    suivi.publier(1001, "expédiée");
    suivi.publier(1002, "expédiée");
    envoyer(r#"{"annuler":1002}"#).await;
    ws.send(Message::Close(None)).await.unwrap();

    println!("-- reçu du serveur");
    while let Some(Ok(message)) = ws.next().await {
        match message {
            Message::Text(t) => println!("   ← {t}"),
            Message::Close(c) => println!("   ← fermeture {c:?}"),
            autre => println!("   ← {autre:?}"),
        }
    }
}
