//! Diffuser vers 1 000 clients WebSocket, puis ce qui arrive à un abonné lent.

use futures_util::StreamExt;
use std::time::{Duration, Instant};
use temps_reel::{Suivi, demarrer};
use tokio::sync::broadcast;

fn memoire_ko() -> u64 {
    let statut = std::fs::read_to_string("/proc/self/status").unwrap();
    let ligne = statut.lines().find(|l| l.starts_with("VmRSS:")).unwrap();
    ligne.split_whitespace().nth(1).unwrap().parse().unwrap()
}

#[tokio::main]
async fn main() {
    const CLIENTS: usize = 1000;
    let suivi = Suivi::new(64);
    let adresse = demarrer(suivi.clone()).await;
    let avant = memoire_ko();
    let mut clients = Vec::new();
    for _ in 0..CLIENTS {
        let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{adresse}/ws"))
            .await
            .unwrap();
        futures_util::SinkExt::send(&mut ws, r#"{"suivre":1001}"#.into())
            .await
            .unwrap();
        clients.push(ws);
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    let apres = memoire_ko();
    println!(
        "-- {CLIENTS} connexions WebSocket ouvertes : {} Ko de plus en mémoire, {:.0} Ko par connexion (client et serveur)",
        apres - avant,
        (apres - avant) as f64 / CLIENTS as f64
    );

    // Chaque client note le moment où il reçoit chacun des 10 événements.
    let mut taches = Vec::new();
    for mut ws in clients {
        taches.push(tokio::spawn(async move {
            let mut instants = Vec::new();
            while instants.len() < 10 {
                match ws.next().await {
                    Some(Ok(m)) if m.is_text() => instants.push(Instant::now()),
                    Some(Ok(_)) => {}
                    _ => break,
                }
            }
            instants
        }));
    }
    let mut envois = Vec::new();
    for i in 0..10 {
        envois.push(Instant::now());
        suivi.publier(1001, &format!("étape {i}"));
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let mut delais: Vec<Duration> = Vec::new();
    for t in taches {
        for (i, recu) in t.await.unwrap().into_iter().enumerate() {
            delais.push(recu - envois[i]);
        }
    }
    delais.sort();
    let centile = |p: f64| delais[((delais.len() - 1) as f64 * p) as usize].as_secs_f64() * 1000.0;
    println!(
        "-- 10 événements vers {CLIENTS} clients : {} réceptions, délai médian {:.1} ms, 99e centile {:.1} ms, maximum {:.1} ms",
        delais.len(),
        centile(0.5),
        centile(0.99),
        centile(1.0)
    );

    println!("-- un canal de diffusion de capacité 16, un abonné qui ne lit pas pendant 40 envois");
    let (envoi, mut lent) = broadcast::channel::<u32>(16);
    for i in 1..=40 {
        envoi.send(i).unwrap();
    }
    println!("   1re lecture : {:?}", lent.recv().await);
    println!("   2e lecture  : {:?}", lent.recv().await);
    let mut reste = 0;
    while lent.try_recv().is_ok() {
        reste += 1;
    }
    println!("   puis {reste} valeurs encore lisibles");
}
