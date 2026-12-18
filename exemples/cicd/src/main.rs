//! Un petit service : GET /sante dit sa version, sa cible et son profil.
//!   cicd           sert sur 0.0.0.0:8080
//!   cicd --version affiche et s'arrête

use axum::Router;
use axum::routing::get;

const IDENTITE: &str = concat!(
    "cicd ",
    env!("CARGO_PKG_VERSION"),
    ", ",
    env!("CIBLE"),
    ", ",
    env!("PROFIL")
);

#[tokio::main]
async fn main() {
    if std::env::args().any(|a| a == "--version") {
        println!("{IDENTITE}");
        return;
    }
    let app = Router::new().route("/sante", get(|| async { IDENTITE }));
    let ecouteur = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(ecouteur, app)
        .with_graceful_shutdown(arret())
        .await
        .unwrap();
}

/// Attend Ctrl-C (SIGINT) ou SIGTERM. Dans un conteneur, le service est le
/// processus 1 : le noyau ne lui applique aucun comportement par défaut, et un
/// SIGTERM non géré est ignoré ; `podman stop` attend alors 10 s, puis tue.
async fn arret() {
    let mut terme =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).unwrap();
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = terme.recv() => {}
    }
}
