//! Le service HTTP : traduit des requêtes en appels au domaine.

use axum::extract::Path;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use boutique_domaine::{Panier, Produit, Reference};

/// Le catalogue de démonstration.
pub fn catalogue() -> Vec<Produit> {
    [
        ("CAF-0042", "Moulin à café manuel", 3490),
        ("THE-0007", "Théière en fonte", 4590),
    ]
    .into_iter()
    .filter_map(|(r, nom, prix_centimes)| {
        Some(Produit {
            reference: Reference::try_from(r).ok()?,
            nom: nom.into(),
            prix_centimes,
        })
    })
    .collect()
}

async fn produit(Path(texte): Path<String>) -> Result<Json<Produit>, (StatusCode, String)> {
    let reference = Reference::try_from(texte.as_str()).map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            format!("référence invalide : {}", e.0),
        )
    })?;
    catalogue()
        .into_iter()
        .find(|p| p.reference == reference)
        .map(Json)
        .ok_or((StatusCode::NOT_FOUND, "produit inconnu".into()))
}

async fn panier_exemple() -> Json<serde_json::Value> {
    let mut panier = Panier::default();
    for p in catalogue() {
        panier.ajouter(p, 10);
    }
    Json(serde_json::json!({ "total_centimes": panier.total_centimes() }))
}

/// Les routes du service.
pub fn routeur() -> Router {
    Router::new()
        .route("/produits/{reference}", get(produit))
        .route("/panier/exemple", get(panier_exemple))
}
