//! Des événements structurés, filtrés par niveau et par cible ; le format
//! JSON ; le prix d'un événement désactivé et d'un événement écrit.

use std::hint::black_box;
use std::time::Instant;
use tracing::{debug, info, warn};
use tracing_subscriber::EnvFilter;

fn traiter(numero: u32, articles: u32, total_centimes: u64) {
    debug!(target: "stock", numero, articles, "réservation du stock");
    info!(numero, total_centimes, "commande acceptée");
    if total_centimes > 100_000 {
        warn!(numero, total_centimes, "montant inhabituel");
    }
}

fn mesure(nom: &str, f: impl Fn(u64)) {
    let n = 2_000_000;
    let debut = Instant::now();
    for i in 0..n {
        f(black_box(i));
    }
    let ns = debut.elapsed().as_nanos() as f64 / n as f64;
    println!("   {nom:<36} {ns:>6.1} ns");
}

fn main() {
    for filtre in ["info", "debug", "warn,stock=debug"] {
        println!("-- filtre {filtre:?}");
        let abonne = tracing_subscriber::fmt()
            .with_env_filter(EnvFilter::new(filtre))
            .without_time()
            .with_ansi(false)
            .finish();
        tracing::subscriber::with_default(abonne, || {
            traiter(1042, 2, 3690);
            traiter(1043, 1, 250_000);
        });
    }

    println!("-- format JSON, filtre \"info\"");
    let abonne = tracing_subscriber::fmt()
        .json()
        .with_env_filter(EnvFilter::new("info"))
        .without_time()
        .finish();
    tracing::subscriber::with_default(abonne, || traiter(1043, 1, 250_000));

    println!("-- coût par appel, filtre \"info\", sortie vers io::sink");
    let abonne = tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new("info"))
        .with_writer(std::io::sink)
        .finish();
    tracing::subscriber::with_default(abonne, || {
        mesure("debug!, désactivé", |i| debug!(numero = i, "réservation"));
        mesure("info!, formaté et écrit", |i| {
            info!(numero = i, "acceptée")
        });
        mesure("format! de la même ligne", |i| {
            black_box(format!("INFO evenements: acceptée numero={i}"));
        });
    });
}
