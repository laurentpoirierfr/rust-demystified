//! Ce qui fuit dans les journaux, et comment l'empêcher.

use traces::{Secret, fin_de_carte};
use tracing::{info, instrument};

#[derive(Debug)]
#[allow(dead_code)] // les champs sont lus par Debug, dans le journal
struct ClientNaif {
    id: String,
    email: String,
    carte: String,
}

#[instrument]
fn payer_naif(client: &ClientNaif, montant_centimes: u64) {
    info!("paiement accepté");
}

#[derive(Debug)]
#[allow(dead_code)]
struct Client {
    id: String,
    email: Secret<String>,
    carte: Secret<String>,
}

#[instrument(skip(client), fields(client = %client.id, carte = %fin_de_carte(&client.carte)))]
fn payer(client: &Client, montant_centimes: u64) {
    info!("paiement accepté");
    info!(?client, "pour mémoire");
}

fn main() {
    tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_target(false)
        .init();
    println!("-- #[instrument] sur des types naïfs");
    let naif = ClientNaif {
        id: "c-17".into(),
        email: "alice.martin@example.org".into(),
        carte: "4970101234569012".into(),
    };
    payer_naif(&naif, 3490);
    println!("-- skip(client), champs choisis, Secret<T>");
    let client = Client {
        id: "c-17".into(),
        email: Secret::new("alice.martin@example.org".into()),
        carte: Secret::new("4970101234569012".into()),
    };
    payer(&client, 3490);
}
