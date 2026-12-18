//! Des requêtes envoyées au routeur sans réseau (tower::ServiceExt::oneshot),
//! et les réponses telles que le client les reçoit.

use api_boutique::{Catalogue, app};
use axum::body::Body;
use axum::http::{Request, header};
use http_body_util::BodyExt;
use tower::ServiceExt;

async fn envoie(
    routeur: &axum::Router,
    methode: &str,
    uri: &str,
    type_corps: Option<&str>,
    corps: &str,
) {
    let mut req = Request::builder().method(methode).uri(uri);
    if let Some(t) = type_corps {
        req = req.header(header::CONTENT_TYPE, t);
    }
    let reponse = routeur
        .clone()
        .oneshot(req.body(Body::from(corps.to_string())).unwrap())
        .await
        .unwrap();
    let statut = reponse.status();
    let type_reponse = reponse
        .headers()
        .get(header::CONTENT_TYPE)
        .map(|v| v.to_str().unwrap().to_string())
        .unwrap_or_default();
    let location = reponse
        .headers()
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_string());
    let octets = reponse.into_body().collect().await.unwrap().to_bytes();
    let texte = String::from_utf8_lossy(&octets);
    println!(
        "-- {methode} {uri}{}",
        if corps.is_empty() {
            String::new()
        } else {
            format!("  {corps}")
        }
    );
    println!(
        "   {statut} {type_reponse}{}",
        location
            .map(|l| format!(" ; Location: {l}"))
            .unwrap_or_default()
    );
    match serde_json::from_slice::<serde_json::Value>(&octets) {
        Ok(v) => {
            for ligne in serde_json::to_string_pretty(&v).unwrap().lines() {
                println!("   {ligne}");
            }
        }
        Err(_) if !texte.is_empty() => println!("   {texte}"),
        Err(_) => {}
    }
}

#[tokio::main]
async fn main() {
    let (routeur, _) = app(Catalogue::default());
    let json = Some("application/json");
    let quoi = std::env::args().nth(1).unwrap_or_default();
    if quoi == "succes" || quoi.is_empty() {
        envoie(
            &routeur,
            "POST",
            "/produits",
            json,
            r#"{"reference":"CAF-0042","nom":" Moulin à café ","prix_centimes":3490,"stock":12}"#,
        )
        .await;
        envoie(
            &routeur,
            "POST",
            "/produits",
            json,
            r#"{"reference":"CAF-0042","nom":"Autre moulin","prix_centimes":2990,"stock":3}"#,
        )
        .await;
        envoie(&routeur, "GET", "/produits/CAF-0042", None, "").await;
        envoie(&routeur, "GET", "/produits/THE-0001", None, "").await;
    }
    if quoi == "validation" || quoi.is_empty() {
        envoie(
            &routeur,
            "POST",
            "/produits",
            json,
            r#"{"reference":"caf-42","nom":"","prix_centimes":0,"stock":50000}"#,
        )
        .await;
        envoie(
            &routeur,
            "POST",
            "/produits",
            json,
            r#"{"reference":"CAF-0043","nom":"Moulin","prix_centimes":"34,90","stock":1}"#,
        )
        .await;
        envoie(
            &routeur,
            "POST",
            "/produits",
            json,
            r#"{"reference":"CAF-0043","nom":"Moulin""#,
        )
        .await;
        envoie(
            &routeur,
            "POST",
            "/produits",
            None,
            r#"{"reference":"CAF-0043"}"#,
        )
        .await;
        envoie(&routeur, "GET", "/produits?limite=0", None, "").await;
        envoie(&routeur, "GET", "/produits?limite=beaucoup", None, "").await;
    }
}
