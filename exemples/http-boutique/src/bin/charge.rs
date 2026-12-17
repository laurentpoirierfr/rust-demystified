//! Le catalogue sous charge : débit et latences selon la concurrence, et le
//! prix d'un client HTTP neuf à chaque requête.

use http_boutique::{Catalogue, catalogue, demarrer};
use std::sync::Arc;
use std::time::{Duration, Instant};

async fn salve(client: &reqwest::Client, url: &str, total: usize, concurrence: usize) {
    let debut = Instant::now();
    let mut taches = tokio::task::JoinSet::new();
    for _ in 0..concurrence {
        let (client, url) = (client.clone(), url.to_string());
        taches.spawn(async move {
            let mut latences = Vec::with_capacity(total / concurrence);
            for _ in 0..total / concurrence {
                let t = Instant::now();
                let r = client.get(&url).send().await.unwrap();
                r.bytes().await.unwrap();
                latences.push(t.elapsed());
            }
            latences
        });
    }
    let mut latences: Vec<Duration> = taches.join_all().await.into_iter().flatten().collect();
    let duree = debut.elapsed();
    latences.sort();
    let centile = |p: usize| latences[latences.len() * p / 100].as_micros();
    println!(
        "   concurrence {concurrence:>3} : {:>6} requêtes/s · médiane {:>5} µs · p99 {:>5} µs",
        (latences.len() as f64 / duree.as_secs_f64()) as u64 / 100 * 100,
        centile(50) / 10 * 10,
        centile(99) / 10 * 10
    );
}

#[tokio::main]
async fn main() {
    let etat = Catalogue::exemple();
    let adresse = demarrer(catalogue(Arc::clone(&etat))).await;
    let url = format!("http://{adresse}/produits/1");
    let client = reqwest::Client::new();
    salve(&client, &url, 2_000, 8).await; // échauffement
    println!(
        "-- 40 000 GET /produits/1, un client partagé, serveur et client dans le même processus"
    );
    for concurrence in [1, 8, 64] {
        salve(&client, &url, 40_000, concurrence).await;
    }
    etat.connexions.lock().unwrap().clear();
    println!("-- 1 000 requêtes l'une après l'autre");
    let debut = Instant::now();
    for _ in 0..1_000 {
        client
            .get(&url)
            .send()
            .await
            .unwrap()
            .bytes()
            .await
            .unwrap();
    }
    println!(
        "   un client partagé       {:>4} ms · {} connexion(s) TCP",
        debut.elapsed().as_millis() / 10 * 10,
        etat.connexions.lock().unwrap().len()
    );
    etat.connexions.lock().unwrap().clear();
    let debut = Instant::now();
    for _ in 0..1_000 {
        let neuf = reqwest::Client::new();
        neuf.get(&url).send().await.unwrap().bytes().await.unwrap();
    }
    println!(
        "   un client par requête   {:>4} ms · {} connexion(s) TCP",
        debut.elapsed().as_millis() / 10 * 10,
        etat.connexions.lock().unwrap().len()
    );
}
