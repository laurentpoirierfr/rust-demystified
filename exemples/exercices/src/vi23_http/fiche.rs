//! VI.23.1 : la fiche produit, une route axum et ses erreurs.

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct Produit {
    pub nom: String,
    pub prix_centimes: u64,
}

/// Les erreurs de l'API, chacune avec son statut.
pub enum ErreurApi {
    Introuvable(String),
    ReferenceInvalide(String),
}

impl IntoResponse for ErreurApi {
    fn into_response(self) -> Response {
        let (statut, message) = match self {
            ErreurApi::Introuvable(r) => {
                (StatusCode::NOT_FOUND, format!("produit {r} introuvable"))
            }
            ErreurApi::ReferenceInvalide(r) => {
                (StatusCode::BAD_REQUEST, format!("référence invalide : {r}"))
            }
        };
        (statut, Json(serde_json::json!({ "erreur": message }))).into_response()
    }
}

type Catalogue = Arc<HashMap<String, Produit>>;

async fn fiche(
    State(catalogue): State<Catalogue>,
    Path(reference): Path<String>,
) -> Result<Json<Produit>, ErreurApi> {
    let valide = reference.len() == 8 && reference.as_bytes()[3] == b'-';
    if !valide {
        return Err(ErreurApi::ReferenceInvalide(reference));
    }
    catalogue
        .get(&reference)
        .cloned()
        .map(Json)
        .ok_or(ErreurApi::Introuvable(reference))
}

pub fn routeur(catalogue: HashMap<String, Produit>) -> Router {
    Router::new()
        .route("/produits/{reference}", get(fiche))
        .with_state(Arc::new(catalogue))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    /// Envoie une requête au routeur, sans réseau, et rend le statut et le corps.
    async fn appeler(app: Router, uri: &str) -> (StatusCode, String) {
        let reponse = app
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let statut = reponse.status();
        let corps = reponse.into_body().collect().await.unwrap().to_bytes();
        (statut, String::from_utf8(corps.to_vec()).unwrap())
    }

    fn app() -> Router {
        let moulin = Produit {
            nom: "Moulin à café".into(),
            prix_centimes: 3490,
        };
        routeur(HashMap::from([("CAF-0042".to_string(), moulin)]))
    }

    #[tokio::test]
    async fn trois_reponses() {
        assert_eq!(
            appeler(app(), "/produits/CAF-0042").await,
            (
                StatusCode::OK,
                r#"{"nom":"Moulin à café","prix_centimes":3490}"#.into()
            )
        );
        assert_eq!(
            appeler(app(), "/produits/CAF-9999").await,
            (
                StatusCode::NOT_FOUND,
                r#"{"erreur":"produit CAF-9999 introuvable"}"#.into()
            )
        );
        assert_eq!(
            appeler(app(), "/produits/moulin").await.0,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(appeler(app(), "/produits").await.0, StatusCode::NOT_FOUND);
    }
}
