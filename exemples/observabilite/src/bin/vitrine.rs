//! Le service public : la fiche d'un produit, qui demande son stock au service stock.

use axum::extract::{Path, RawQuery};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Router, middleware};
use observabilite::{installer, metriques, observer, propager, trace_id};
use std::time::Duration;
use tracing::Instrument;

async fn fiche(Path(reference): Path<String>, RawQuery(q): RawQuery) -> Result<String, StatusCode> {
    tracing::info!(reference, "fiche demandée");
    let prix = async {
        tokio::time::sleep(Duration::from_millis(5)).await;
        3490
    }
    .instrument(tracing::info_span!("calcul_prix"))
    .await;
    let url = format!(
        "http://127.0.0.1:18081/stock/{reference}{}",
        q.map(|q| format!("?{q}")).unwrap_or_default()
    );
    let reponse = async { propager(reqwest::Client::new().get(&url)).send().await }
        .instrument(tracing::info_span!(
            "appel_stock",
            otel.kind = "client",
            otel.name = "GET /stock/{reference}"
        ))
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    if reponse.status() == reqwest::StatusCode::NOT_FOUND {
        tracing::warn!(reference, trace_id = %trace_id(), "produit sans stock connu");
        return Err(StatusCode::NOT_FOUND);
    }
    let stock = reponse.text().await.map_err(|_| StatusCode::BAD_GATEWAY)?;
    Ok(format!("{reference} : {prix} centimes, stock {stock}"))
}

#[tokio::main]
async fn main() {
    let fournisseur = installer("vitrine");
    let prometheus = metriques();
    let app = Router::new()
        .route("/fiche/{reference}", get(fiche))
        .route_layer(middleware::from_fn(observer))
        .route(
            "/metrics",
            get(move || std::future::ready(prometheus.render())),
        );
    let ecouteur = tokio::net::TcpListener::bind("127.0.0.1:18080")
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
