//! La chaîne de préparation : un canal borné vers trois préparateurs, une
//! réponse par oneshot, un timeout, et un watch pour la configuration.

use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::timeout;
use tokio_boutique::Horloge;

struct Commande {
    numero: u32,
    articles: u32,
    reponse: oneshot::Sender<String>,
}

async fn preparateur(
    id: u32,
    file: std::sync::Arc<tokio::sync::Mutex<mpsc::Receiver<Commande>>>,
    cadence: watch::Receiver<u64>,
) -> u32 {
    let mut preparees = 0;
    loop {
        let commande = { file.lock().await.recv().await };
        let Some(commande) = commande else { break };
        let ms_par_article = *cadence.borrow();
        tokio::time::sleep(Duration::from_millis(
            ms_par_article * commande.articles as u64,
        ))
        .await;
        preparees += 1;
        let _ = commande
            .reponse
            .send(format!("commande {} préparée par P{id}", commande.numero));
    }
    preparees
}

#[tokio::main]
async fn main() {
    let h = Horloge::new();
    let (envoi, reception) = mpsc::channel::<Commande>(4);
    let file = std::sync::Arc::new(tokio::sync::Mutex::new(reception));
    let (reglage, cadence) = watch::channel(10_u64);

    let preparateurs: Vec<_> = (1..=3)
        .map(|id| tokio::spawn(preparateur(id, file.clone(), cadence.clone())))
        .collect();

    let mut reponses = Vec::new();
    let mut attente_max = Duration::ZERO;
    for numero in 1..=20 {
        let (repondre, reponse) = oneshot::channel();
        let debut = std::time::Instant::now();
        envoi
            .send(Commande {
                numero,
                articles: 1 + numero % 4,
                reponse: repondre,
            })
            .await
            .unwrap();
        attente_max = attente_max.max(debut.elapsed());
        reponses.push((numero, reponse));
        if numero == 10 {
            reglage.send(5).unwrap(); // renfort : deux fois plus rapide
            println!("-- {} ms : cadence passée à 5 ms par article", h.ms());
        }
    }
    drop(envoi);
    println!(
        "-- {} ms : 20 commandes envoyées ; attente max pour envoyer : {} ms (canal de 4 places)",
        h.ms(),
        (attente_max.as_millis() + 5) / 10 * 10
    );

    let mut a_temps = 0;
    for (numero, reponse) in reponses {
        match timeout(Duration::from_millis(150), reponse).await {
            Ok(Ok(_)) => a_temps += 1,
            Ok(Err(_)) => println!("   commande {numero} : préparateur disparu"),
            Err(_) => println!("   commande {numero} : pas de réponse en 150 ms"),
        }
    }
    let par: Vec<u32> = futures_somme(preparateurs).await;
    println!(
        "-- {} ms : {a_temps} réponses à temps ; commandes par préparateur {par:?}",
        h.ms()
    );
}

async fn futures_somme(taches: Vec<tokio::task::JoinHandle<u32>>) -> Vec<u32> {
    let mut v = Vec::new();
    for t in taches {
        v.push(t.await.unwrap());
    }
    v
}
