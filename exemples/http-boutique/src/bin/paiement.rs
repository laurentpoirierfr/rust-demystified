//! Appeler le service de paiement : délai, nouvelles tentatives, clé
//! d'idempotence.

use http_boutique::{Banque, DemandePaiement, Recu, banque, demarrer};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Debug)]
enum ErreurPaiement {
    Refuse(String),
    Indisponible(String),
}

/// Paie une commande : 3 tentatives au plus, 500 ms chacune, et une attente
/// croissante entre deux. On ne réessaie pas un refus (4xx).
async fn payer(
    client: &reqwest::Client,
    adresse: SocketAddr,
    commande: u32,
    montant_centimes: u64,
    cle: bool,
) -> (Result<Recu, ErreurPaiement>, Vec<String>) {
    let mut journal = Vec::new();
    let mut derniere = String::new();
    for tentative in 1..=3 {
        if tentative > 1 {
            tokio::time::sleep(Duration::from_millis(100 * 2u64.pow(tentative - 2))).await;
        }
        let mut requete = client
            .post(format!("http://{adresse}/paiements"))
            .timeout(Duration::from_millis(500))
            .json(&DemandePaiement {
                commande,
                montant_centimes,
            });
        if cle {
            requete = requete.header("idempotency-key", format!("commande-{commande}"));
        }
        match requete.send().await {
            Ok(r) if r.status().is_success() => {
                journal.push(format!("{}", r.status()));
                return (Ok(r.json().await.unwrap()), journal);
            }
            Ok(r) if r.status().is_client_error() => {
                let statut = r.status();
                journal.push(format!("{statut}"));
                return (
                    Err(ErreurPaiement::Refuse(r.text().await.unwrap())),
                    journal,
                );
            }
            Ok(r) => derniere = format!("{}", r.status()),
            Err(e) if e.is_timeout() => derniere = "délai dépassé".into(),
            Err(e) => derniere = e.to_string(),
        }
        journal.push(derniere.clone());
    }
    (Err(ErreurPaiement::Indisponible(derniere)), journal)
}

#[tokio::main]
async fn main() {
    let etat = Arc::new(Banque::default());
    let adresse = demarrer(banque(etat.clone())).await;
    let client = reqwest::Client::new();
    let cas = [
        ("normale", 1, 3490, true),
        ("surcharge passagère", 2, 4900, true),
        ("au-delà du plafond", 4, 250_000, true),
        ("lente, sans clé", 3, 3490, false),
        ("lente, avec clé", 5, 3490, true),
        ("lente, traitée dans le gestionnaire", 6, 3490, true),
    ];
    for (nom, commande, montant, cle) in cas {
        let debut = Instant::now();
        let (resultat, journal) = payer(&client, adresse, commande, montant, cle).await;
        println!(
            "-- commande {commande} ({nom}) : {} ms",
            (debut.elapsed().as_millis() + 50) / 100 * 100
        );
        println!("   tentatives : {}", journal.join(" → "));
        match resultat {
            Ok(recu) => println!("   payée : {}", recu.paiement),
            Err(ErreurPaiement::Refuse(motif)) => println!("   refusée : {motif}"),
            Err(ErreurPaiement::Indisponible(motif)) => {
                println!("   service indisponible : {motif}")
            }
        }
    }
    tokio::time::sleep(Duration::from_secs(1)).await;
    let debits = etat.debits.lock().unwrap();
    for commande in [1, 2, 3, 4, 5, 6] {
        let n = debits.iter().filter(|&&c| c == commande).count();
        println!("-- débits pour la commande {commande} : {n}");
    }
}
