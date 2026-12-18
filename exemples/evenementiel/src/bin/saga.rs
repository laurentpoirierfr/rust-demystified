//! Une saga de commande chorégraphiée : trois services, aucun chef d'orchestre,
//! seulement des événements sur NATS JetStream.

use async_nats::jetstream::Context;
use async_nats::jetstream::consumer::pull;
use async_nats::jetstream::stream::Stream;
use evenementiel::flux_neuf;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

/// Les données de la commande, portées par chaque événement de la saga.
#[derive(Clone, Serialize, Deserialize)]
struct Commande {
    numero: u32,
    reference: String,
    quantite: u32,
    carte: String,
}

type Journal = Arc<Mutex<Vec<String>>>;

fn noter(journal: &Journal, service: &str, sens: &str, sujet: &str, c: &Commande) {
    let sujet = sujet.trim_start_matches("boutique.");
    journal.lock().unwrap().push(format!(
        "   {service:<9} {sens} {sujet:<17} commande {} : {} × {}",
        c.numero, c.quantite, c.reference
    ));
}

async fn publier(js: &Context, journal: &Journal, service: &str, sujet: &str, c: &Commande) {
    noter(journal, service, "→", sujet, c);
    js.publish(sujet.to_string(), serde_json::to_vec(c).unwrap().into())
        .await
        .unwrap()
        .await
        .unwrap();
}

/// Démarre un service : un consommateur durable sur ses sujets, et une
/// fonction appelée pour chaque événement reçu.
async fn service<F, Fut>(
    flux: &Stream,
    nom: &'static str,
    sujets: &[&str],
    journal: Journal,
    traiter: F,
) where
    F: Fn(String, Commande) -> Fut + Send + 'static,
    Fut: Future<Output = ()> + Send,
{
    let consommateur = flux
        .create_consumer(pull::Config {
            durable_name: Some(nom.into()),
            filter_subjects: sujets.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        })
        .await
        .unwrap();
    tokio::spawn(async move {
        let mut messages = consommateur.messages().await.unwrap();
        while let Some(Ok(m)) = messages.next().await {
            let c: Commande = serde_json::from_slice(&m.payload).unwrap();
            noter(&journal, nom, "←", &m.subject, &c);
            traiter(m.subject.to_string(), c).await;
            m.ack().await.unwrap();
        }
    });
}

#[tokio::main]
async fn main() {
    let (_, js, flux) = flux_neuf("BOUTIQUE", &["boutique.>"]).await;
    let journal: Journal = Arc::default();
    let stock = Arc::new(Mutex::new(HashMap::from([
        ("CAF-0042".to_string(), 1),
        ("FIL-0007".to_string(), 500),
    ])));

    // Service de stock : réserve, refuse, ou libère (compensation).
    let (j, s, js2) = (journal.clone(), stock.clone(), js.clone());
    service(
        &flux,
        "stock",
        &["boutique.commande.creee", "boutique.paiement.refuse"],
        journal.clone(),
        move |sujet, c| {
            let (j, s, js) = (j.clone(), s.clone(), js2.clone());
            async move {
                if sujet == "boutique.paiement.refuse" {
                    *s.lock().unwrap().get_mut(&c.reference).unwrap() += c.quantite;
                    publier(&js, &j, "stock", "boutique.stock.libere", &c).await;
                    return;
                }
                let reserve = {
                    let mut stock = s.lock().unwrap();
                    let disponible = stock.get_mut(&c.reference).unwrap();
                    let ok = *disponible >= c.quantite;
                    if ok {
                        *disponible -= c.quantite;
                    }
                    ok
                };
                let suite = if reserve {
                    "boutique.stock.reserve"
                } else {
                    "boutique.stock.refuse"
                };
                publier(&js, &j, "stock", suite, &c).await;
            }
        },
    )
    .await;

    // Service de paiement : débite la carte, si elle est acceptée.
    let (j, js2) = (journal.clone(), js.clone());
    service(
        &flux,
        "paiement",
        &["boutique.stock.reserve"],
        journal.clone(),
        move |_, c| {
            let (j, js) = (j.clone(), js2.clone());
            async move {
                let suite = if c.carte.ends_with("refusee") {
                    "boutique.paiement.refuse"
                } else {
                    "boutique.paiement.accepte"
                };
                publier(&js, &j, "paiement", suite, &c).await;
            }
        },
    )
    .await;

    // Service des commandes : écoute les issues possibles de la saga.
    let (fin, mut fins) = mpsc::channel::<(u32, &'static str)>(8);
    let sujets_fin = [
        "boutique.stock.refuse",
        "boutique.paiement.accepte",
        "boutique.stock.libere",
    ];
    service(
        &flux,
        "commandes",
        &sujets_fin,
        journal.clone(),
        move |sujet, c| {
            let fin = fin.clone();
            async move {
                let statut = match sujet.as_str() {
                    "boutique.paiement.accepte" => "confirmée",
                    "boutique.stock.refuse" => "refusée, stock insuffisant",
                    _ => "annulée, paiement refusé, stock rendu",
                };
                fin.send((c.numero, statut)).await.unwrap();
            }
        },
    )
    .await;

    let commandes = [
        (1001, "CAF-0042", 1, "4970-ok"),
        (1002, "CAF-0042", 1, "4970-ok"),
        (1003, "FIL-0007", 10, "4000-refusee"),
    ];
    for (numero, reference, quantite, carte) in commandes {
        let c = Commande {
            numero,
            reference: reference.into(),
            quantite,
            carte: carte.into(),
        };
        println!("-- commande {numero} : {quantite} × {reference}, carte {carte}");
        publier(&js, &journal, "commandes", "boutique.commande.creee", &c).await;
        let (n, statut) = fins.recv().await.unwrap();
        for ligne in journal.lock().unwrap().drain(..) {
            println!("{ligne}");
        }
        println!("   ⇒ commande {n} {statut}");
    }
    let (cafe, filtre) = {
        let stock = stock.lock().unwrap();
        (stock["CAF-0042"], stock["FIL-0007"])
    };
    println!("-- stock final : CAF-0042 {cafe}, FIL-0007 {filtre}");
    let info = js
        .get_stream("BOUTIQUE")
        .await
        .unwrap()
        .info()
        .await
        .unwrap()
        .state
        .messages;
    println!("-- {info} événements gardés dans le flux BOUTIQUE");
}
