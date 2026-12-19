//! VI.23.2 : ajouter une ligne au panier, et les statuts d'un corps JSON.

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct NouvelleLigne {
    pub reference: String,
    pub quantite: u32,
}

#[derive(Default)]
pub struct Panier {
    pub lignes: Vec<(String, u32)>,
}

/// 201 si la ligne est ajoutée, 422 pour une quantité nulle ou excessive.
async fn ajouter(
    State(panier): State<Arc<Mutex<Panier>>>,
    Json(ligne): Json<NouvelleLigne>,
) -> Result<StatusCode, (StatusCode, String)> {
    if !(1..=99).contains(&ligne.quantite) {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("quantité hors limites : {}", ligne.quantite),
        ));
    }
    panier
        .lock()
        .expect("verrou empoisonné")
        .lignes
        .push((ligne.reference, ligne.quantite));
    Ok(StatusCode::CREATED)
}

pub fn routeur(panier: Arc<Mutex<Panier>>) -> Router {
    Router::new()
        .route("/panier/lignes", post(ajouter))
        .with_state(panier)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, header};
    use tower::ServiceExt;

    async fn poster(app: Router, type_contenu: Option<&str>, corps: &str) -> StatusCode {
        let mut requete = Request::post("/panier/lignes");
        if let Some(t) = type_contenu {
            requete = requete.header(header::CONTENT_TYPE, t);
        }
        app.oneshot(requete.body(Body::from(corps.to_string())).unwrap())
            .await
            .unwrap()
            .status()
    }

    #[tokio::test]
    async fn chaque_faute_son_statut() {
        let panier = Arc::new(Mutex::new(Panier::default()));
        let app = || routeur(Arc::clone(&panier));
        let json = Some("application/json");
        assert_eq!(
            poster(app(), json, r#"{"reference":"CAF-0042","quantite":2}"#).await,
            StatusCode::CREATED
        );
        // Sans en-tête Content-Type : 415, le corps n'est même pas lu.
        assert_eq!(
            poster(app(), None, r#"{"reference":"CAF-0042","quantite":2}"#).await,
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );
        // JSON mal formé : 400.
        assert_eq!(
            poster(app(), json, r#"{"reference":"CAF-0042","#).await,
            StatusCode::BAD_REQUEST
        );
        // JSON bien formé, mais pas une `NouvelleLigne` : 422, rejeté par axum.
        assert_eq!(
            poster(app(), json, r#"{"reference":"CAF-0042","quantite":-1}"#).await,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        // Une `NouvelleLigne`, mais hors des règles : 422, rejeté par le gestionnaire.
        assert_eq!(
            poster(app(), json, r#"{"reference":"CAF-0042","quantite":0}"#).await,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(panier.lock().unwrap().lignes, [("CAF-0042".to_string(), 2)]);
    }
}
