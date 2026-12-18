//! Un programme court qui produit un span, puis s'arrête avec ou sans vider
//! la file de l'exportateur.
//!   courte avec | courte sans

#[tokio::main]
async fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    let fournisseur = observabilite::installer(&format!("courte-{mode}"));
    tracing::info_span!("import_catalogue", lignes = 1000).in_scope(|| {
        tracing::info!("catalogue importé");
    });
    if mode == "avec" {
        fournisseur.shutdown().unwrap();
    }
}
