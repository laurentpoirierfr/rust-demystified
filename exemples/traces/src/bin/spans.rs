//! Trois commandes traitées en même temps : sans span, les lignes se mêlent ;
//! avec des spans, chacune porte sa commande. Puis la durée de chaque span.

use std::time::Duration;
use std::time::Instant;
use tracing::Subscriber;
use tracing::span::{Attributes, Id};
use tracing::{Instrument, info, info_span, instrument};
use tracing_subscriber::layer::{Context, Layer, SubscriberExt};
use tracing_subscriber::registry::LookupSpan;

/// Une couche maison : note l'heure d'ouverture de chaque span, et affiche
/// sa durée à la fermeture, arrondie à 10 ms.
struct Durees;

impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for Durees {
    fn on_new_span(&self, _: &Attributes<'_>, id: &Id, ctx: Context<'_, S>) {
        let span = ctx.span(id).unwrap();
        span.extensions_mut().insert(Instant::now());
    }

    fn on_close(&self, id: Id, ctx: Context<'_, S>) {
        let span = ctx.span(&id).unwrap();
        let debut = *span.extensions().get::<Instant>().unwrap();
        println!(
            "   fin de {:<9} {:>3} ms",
            span.name(),
            (debut.elapsed().as_millis() + 5) / 10 * 10
        );
    }
}

async fn attendre(ms: u64) {
    tokio::time::sleep(Duration::from_millis(ms)).await;
}

/// Sans span : rien ne dit de quelle commande parle chaque ligne.
async fn traiter_sans_span(paiement_ms: u64) {
    info!("stock réservé");
    attendre(paiement_ms).await;
    info!("paiement accepté");
    attendre(10).await;
    info!("bon de préparation émis");
}

#[instrument(skip_all)]
async fn reserver(articles: u32) {
    attendre(1).await;
    info!(articles, "stock réservé");
}

#[instrument(skip(paiement_ms))]
async fn payer(montant_centimes: u64, paiement_ms: u64) {
    attendre(paiement_ms).await;
    info!("paiement accepté");
}

#[instrument(skip(paiement_ms))]
async fn traiter(numero: u32, client: &str, paiement_ms: u64) {
    reserver(numero % 3 + 1).await;
    payer(3490, paiement_ms).await;
    attendre(10).await;
    info!("bon de préparation émis");
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let cas = [(1042, "c-17", 30), (1043, "c-08", 10), (1044, "c-23", 25)];

    println!("-- sans span");
    let abonne = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_target(false)
        .finish();
    let garde = tracing::subscriber::set_default(abonne);
    tokio::join!(
        traiter_sans_span(cas[0].2),
        traiter_sans_span(cas[1].2),
        traiter_sans_span(cas[2].2)
    );
    drop(garde);

    println!("-- avec #[instrument]");
    let abonne = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_target(false)
        .finish();
    let garde = tracing::subscriber::set_default(abonne);
    tokio::join!(
        traiter(cas[0].0, cas[0].1, cas[0].2),
        traiter(cas[1].0, cas[1].1, cas[1].2),
        traiter(cas[2].0, cas[2].1, cas[2].2)
    );
    drop(garde);

    println!("-- une couche de plus : la durée de chaque span");
    let abonne = tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .without_time()
                .with_ansi(false)
                .with_target(false),
        )
        .with(Durees);
    let garde = tracing::subscriber::set_default(abonne);
    async {
        traiter(1045, "c-41", 50).await;
    }
    .instrument(info_span!(
        "requete",
        methode = "POST",
        chemin = "/commandes"
    ))
    .await;
    drop(garde);
}
