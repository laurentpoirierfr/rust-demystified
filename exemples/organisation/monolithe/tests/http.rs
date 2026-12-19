//! Un test d'intégration : il ne voit que l'API publique de la crate.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

#[tokio::test]
async fn reference_invalide_refusee() {
    let requete = Request::get("/produits/caf-42")
        .body(Body::empty())
        .expect("requête");
    let reponse = boutique::api::routeur()
        .oneshot(requete)
        .await
        .expect("réponse");
    assert_eq!(reponse.status(), StatusCode::BAD_REQUEST);
}
