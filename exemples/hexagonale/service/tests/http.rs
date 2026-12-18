//! L'adaptateur HTTP, testé avec des adaptateurs en mémoire et un catalogue en panne.

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use hexa_domaine::{Catalogue, ErreurInfra, PasserCommande};
use hexa_service::http::routeur;
use hexa_service::memoire::{JournalNotifications, MemoireCommandes};
use http_body_util::BodyExt;
use std::sync::Arc;
use tower::ServiceExt;

struct CatalogueEnPanne;

impl Catalogue for CatalogueEnPanne {
    async fn prix_et_stock(&self, _: &str) -> Result<Option<(u64, u32)>, ErreurInfra> {
        Err(ErreurInfra("connexion refusée par 10.0.3.7:5432".into()))
    }
    async fn reserver(&self, _: &str, _: u32) -> Result<bool, ErreurInfra> {
        unreachable!()
    }
    async fn liberer(&self, _: &str, _: u32) -> Result<(), ErreurInfra> {
        unreachable!()
    }
}

#[tokio::test]
async fn une_panne_devient_503_sans_detail_technique() {
    let cas = PasserCommande {
        catalogue: CatalogueEnPanne,
        commandes: MemoireCommandes::default(),
        notifications: JournalNotifications::default(),
    };
    let req = Request::post("/commandes")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            r#"{"client":"alice","lignes":[{"reference":"CAF-0042","quantite":1}]}"#,
        ))
        .unwrap();
    let r = routeur(Arc::new(cas)).oneshot(req).await.unwrap();
    assert_eq!(r.status(), StatusCode::SERVICE_UNAVAILABLE);
    let corps =
        String::from_utf8(r.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap();
    assert!(
        !corps.contains("10.0.3.7"),
        "fuite d'un détail technique : {corps}"
    );
}
