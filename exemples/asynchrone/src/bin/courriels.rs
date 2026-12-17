//! Mille e-mails de confirmation : un par un, puis tous ensemble ; join! et
//! select! pour combiner des futures.

use asynchrone::{LATENCE, envoyer};
use std::time::{Duration, Instant};
use tokio::task::JoinSet;

#[tokio::main]
async fn main() {
    println!(
        "-- serveur de messagerie : {} ms par e-mail",
        LATENCE.as_millis()
    );

    let debut = Instant::now();
    let mut envoyes = 0;
    for commande in 1..=100 {
        if envoyer(commande).await.is_ok() {
            envoyes += 1;
        }
    }
    println!(
        "   100 e-mails, un par un (await dans une boucle) : {envoyes} envoyés · {} ms",
        debut.elapsed().as_millis()
    );

    let debut = Instant::now();
    let mut taches = JoinSet::new();
    for commande in 1..=1000 {
        taches.spawn(envoyer(commande));
    }
    let mut erreurs = Vec::new();
    let mut envoyes = 0;
    while let Some(resultat) = taches.join_next().await {
        match resultat.unwrap() {
            Ok(_) => envoyes += 1,
            Err(e) => erreurs.push(e),
        }
    }
    erreurs.sort_by_key(|e| (e.len(), e.clone()));
    println!(
        "   1000 e-mails, 1000 tâches (JoinSet) : {envoyes} envoyés · {} ms",
        debut.elapsed().as_millis()
    );
    println!("   refusés : {erreurs:?}");

    // join! : attendre plusieurs futures différentes, en même temps.
    let debut = Instant::now();
    let (email, facture, stock) = tokio::join!(
        envoyer(1001),
        async {
            tokio::time::sleep(Duration::from_millis(30)).await;
            "facture générée"
        },
        async {
            tokio::time::sleep(Duration::from_millis(10)).await;
            "stock réservé"
        },
    );
    println!(
        "-- join! : {email:?}, {facture:?}, {stock:?} · {} ms",
        debut.elapsed().as_millis()
    );

    // select! : la première qui termine gagne, les autres sont abandonnées.
    for delai in [50, 5] {
        let debut = Instant::now();
        tokio::select! {
            r = envoyer(1002) => println!("-- select!, délai {delai} ms : envoyé {r:?} · {} ms", debut.elapsed().as_millis()),
            _ = tokio::time::sleep(Duration::from_millis(delai)) => {
                println!("-- select!, délai {delai} ms : abandon, serveur trop lent · {} ms", debut.elapsed().as_millis())
            }
        }
    }
}
