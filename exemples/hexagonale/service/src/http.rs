//! L'adaptateur HTTP : il traduit une requête en appel du cas d'usage, et une
//! erreur du domaine en statut HTTP. Aucune règle métier ici.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use hexa_domaine::{Catalogue, Commandes, ErreurCommande, Notifications, PasserCommande};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

#[derive(Deserialize)]
pub struct Demande {
    pub client: String,
    pub lignes: Vec<DemandeLigne>,
}

#[derive(Deserialize)]
pub struct DemandeLigne {
    pub reference: String,
    pub quantite: u32,
}

fn reponse(e: ErreurCommande) -> Response {
    let (statut, message) = match &e {
        ErreurCommande::Vide => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "commande vide".to_string(),
        ),
        ErreurCommande::QuantiteNulle(r) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("quantité nulle pour {r}"),
        ),
        ErreurCommande::ProduitInconnu(r) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("produit inconnu : {r}"),
        ),
        ErreurCommande::StockInsuffisant {
            reference,
            demande,
            disponible,
        } => (
            StatusCode::CONFLICT,
            format!(
                "stock insuffisant pour {reference} : {demande} demandé(s), {disponible} disponible(s)"
            ),
        ),
        // Le détail technique va dans les journaux, pas chez le client.
        ErreurCommande::Infrastructure(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            "réessayez plus tard".to_string(),
        ),
    };
    (statut, Json(json!({ "erreur": message }))).into_response()
}

async fn passer<C, R, N>(
    State(cas): State<Arc<PasserCommande<C, R, N>>>,
    Json(d): Json<Demande>,
) -> Response
where
    C: Catalogue + Send + Sync,
    R: Commandes + Send + Sync,
    N: Notifications + Send + Sync,
{
    let lignes: Vec<(&str, u32)> = d
        .lignes
        .iter()
        .map(|l| (l.reference.as_str(), l.quantite))
        .collect();
    match cas.executer(&d.client, &lignes).await {
        Ok(c) => (
            StatusCode::CREATED,
            Json(json!({ "numero": c.numero, "total_centimes": c.total_centimes() })),
        )
            .into_response(),
        Err(e) => reponse(e),
    }
}

/// Le routeur, pour n'importe quels adaptateurs secondaires.
pub fn routeur<C, R, N>(cas: Arc<PasserCommande<C, R, N>>) -> Router
where
    C: Catalogue + Send + Sync + 'static,
    R: Commandes + Send + Sync + 'static,
    N: Notifications + Send + Sync + 'static,
{
    Router::new()
        .route("/commandes", post(passer::<C, R, N>))
        .with_state(cas)
}
