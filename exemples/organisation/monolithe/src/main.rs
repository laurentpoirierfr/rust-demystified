//! Le programme : lire la configuration, assembler, servir. Rien d'autre.

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let adresse = std::env::var("ADRESSE").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let ecoute = tokio::net::TcpListener::bind(&adresse).await?;
    axum::serve(ecoute, boutique::api::routeur()).await
}
