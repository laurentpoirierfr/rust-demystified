//! Le service interne du stock.

use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Router, middleware};
use observabilite::{installer, metriques, observer};
use std::collections::HashMap;
use std::time::Duration;

async fn stock(
    Path(reference): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Result<String, StatusCode> {
    let attente = if q.contains_key("lent") { 300 } else { 20 };
    async {
        tokio::time::sleep(Duration::from_millis(attente)).await;
    }
    .instrument(tracing::info_span!(
        "lecture_base",
        db.system = "postgresql",
        db.operation = "SELECT"
    ))
    .await;
    match reference.as_str() {
        "CAF-0042" => Ok("1".into()),
        "FIL-0007" => Ok("500".into()),
        _ => {
            tracing::warn!(reference, "référence inconnue");
            Err(StatusCode::NOT_FOUND)
        }
    }
}

use tracing::Instrument;

#[tokio::main]
async fn main() {
    let fournisseur = installer("stock");
    let prometheus = metriques();
    let app = Router::new()
        .route("/stock/{reference}", get(stock))
        .route_layer(middleware::from_fn(observer))
        .route(
            "/metrics",
            get(move || std::future::ready(prometheus.render())),
        );
    let ecouteur = tokio::net::TcpListener::bind("127.0.0.1:18081")
        .await
        .unwrap();
    axum::serve(ecouteur, app)
        .with_graceful_shutdown(async {
            tokio::signal::ctrl_c().await.unwrap();
        })
        .await
        .unwrap();
    fournisseur.shutdown().unwrap();
}
