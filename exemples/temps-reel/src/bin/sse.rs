//! Un client SSE qui lit le flux brut, se déconnecte, puis reprend où il en
//! était grâce à Last-Event-ID.

use futures_util::StreamExt;
use std::time::Duration;
use temps_reel::{Suivi, demarrer};

/// Lit `n` événements du flux, et affiche le texte brut reçu.
async fn lire(reponse: reqwest::Response, n: usize) -> String {
    let mut flux = reponse.bytes_stream();
    let mut octets = Vec::new();
    let mut dernier = String::new();
    // Accumuler les octets : un caractère accentué peut être coupé entre deux morceaux.
    while String::from_utf8_lossy(&octets).matches("\n\n").count() < n {
        octets.extend_from_slice(&flux.next().await.unwrap().unwrap());
    }
    let texte = String::from_utf8(octets).unwrap();
    for bloc in texte.split("\n\n").filter(|b| !b.is_empty()) {
        for ligne in bloc.lines() {
            println!("   | {ligne}");
            if let Some(id) = ligne.strip_prefix("id: ") {
                dernier = id.to_string();
            }
        }
        println!("   |");
    }
    dernier
}

#[tokio::main]
async fn main() {
    let suivi = Suivi::new(16);
    let adresse = demarrer(suivi.clone()).await;
    let url = format!("http://{adresse}/evenements");
    let client = reqwest::Client::new();

    let reponse = client.get(&url).send().await.unwrap();
    println!(
        "-- GET /evenements : {}, content-type {:?}",
        reponse.status(),
        reponse.headers()["content-type"]
    );
    let publication = {
        let suivi = suivi.clone();
        tokio::spawn(async move {
            for statut in ["payée", "préparée", "expédiée"] {
                tokio::time::sleep(Duration::from_millis(20)).await;
                suivi.publier(1001, statut);
            }
        })
    };
    let dernier = lire(reponse, 3).await;
    publication.await.unwrap();
    println!(
        "-- le client se déconnecte après l'événement {dernier} ; deux événements passent sans lui"
    );
    suivi.publier(1001, "en livraison");
    suivi.publier(1002, "payée");
    tokio::time::sleep(Duration::from_millis(50)).await;

    let reponse = client
        .get(&url)
        .header("Last-Event-ID", &dernier)
        .send()
        .await
        .unwrap();
    println!("-- reconnexion avec Last-Event-ID: {dernier}");
    let suivi2 = suivi.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        suivi2.publier(1001, "livrée");
    });
    lire(reponse, 3).await;
}
