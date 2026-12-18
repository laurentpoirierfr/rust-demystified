//! Les tests de l'API : le routeur est appelé sans réseau, et le contrat tiré
//! du code est comparé au contrat publié (openapi.json).

use api_boutique::{Catalogue, app};
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn appel(
    routeur: &axum::Router,
    methode: &str,
    uri: &str,
    corps: Option<Value>,
) -> (StatusCode, String, Value) {
    let mut req = Request::builder().method(methode).uri(uri);
    let body = match corps {
        Some(v) => {
            req = req.header(header::CONTENT_TYPE, "application/json");
            Body::from(v.to_string())
        }
        None => Body::empty(),
    };
    let r = routeur
        .clone()
        .oneshot(req.body(body).unwrap())
        .await
        .unwrap();
    let statut = r.status();
    let type_ = r
        .headers()
        .get(header::CONTENT_TYPE)
        .map(|v| v.to_str().unwrap().to_string())
        .unwrap_or_default();
    let octets = r.into_body().collect().await.unwrap().to_bytes();
    (
        statut,
        type_,
        serde_json::from_slice(&octets).unwrap_or(Value::Null),
    )
}

fn moulin() -> Value {
    json!({"reference": "CAF-0042", "nom": "Moulin à café", "prix_centimes": 3490, "stock": 12})
}

#[tokio::test]
async fn creer_puis_lire() {
    let (routeur, _) = app(Catalogue::default());
    let (s, _, _) = appel(&routeur, "POST", "/produits", Some(moulin())).await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, _, corps) = appel(&routeur, "GET", "/produits/CAF-0042", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(corps["prix_centimes"], 3490);
}

#[tokio::test]
async fn chaque_erreur_est_un_probleme() {
    let (routeur, _) = app(Catalogue::default());
    appel(&routeur, "POST", "/produits", Some(moulin())).await;
    let cas = [
        ("POST", "/produits", Some(moulin()), StatusCode::CONFLICT),
        ("GET", "/produits/THE-0001", None, StatusCode::NOT_FOUND),
        (
            "POST",
            "/produits",
            Some(json!({"reference": "x", "nom": "", "prix_centimes": 0, "stock": 0})),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            "POST",
            "/produits",
            Some(json!({"reference": "CAF-0001"})),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            "GET",
            "/produits?limite=101",
            None,
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        ("GET", "/produits?limite=x", None, StatusCode::BAD_REQUEST),
    ];
    for (methode, uri, corps, attendu) in cas {
        let (s, type_, p) = appel(&routeur, methode, uri, corps).await;
        assert_eq!(s, attendu, "{methode} {uri}");
        assert_eq!(type_, "application/problem+json", "{methode} {uri}");
        assert_eq!(p["status"], attendu.as_u16(), "{methode} {uri}");
        assert!(p["type"].as_str().unwrap().starts_with("/problemes/"));
    }
}

#[tokio::test]
async fn la_validation_rapporte_tous_les_champs() {
    let (routeur, _) = app(Catalogue::default());
    let corps = json!({"reference": "caf-42", "nom": "", "prix_centimes": 0, "stock": 50000});
    let (_, _, p) = appel(&routeur, "POST", "/produits", Some(corps)).await;
    let champs: Vec<&str> = p["erreurs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["champ"].as_str().unwrap())
        .collect();
    assert_eq!(champs, ["reference", "nom", "prix_centimes", "stock"]);
}

/// Les chemins JSON où deux documents diffèrent.
fn differences(chemin: &str, a: &Value, b: &Value, sortie: &mut Vec<String>) {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for (k, v) in x {
                match y.get(k) {
                    Some(w) => differences(&format!("{chemin}/{k}"), v, w, sortie),
                    None => sortie.push(format!("seulement dans le code    : {chemin}/{k}")),
                }
            }
            for k in y.keys().filter(|k| !x.contains_key(*k)) {
                sortie.push(format!("seulement dans le contrat : {chemin}/{k}"));
            }
        }
        _ if a != b => sortie.push(format!("valeur différente         : {chemin}")),
        _ => {}
    }
}

#[test]
fn le_contrat_publie_correspond_au_code() {
    let (_, contrat) = app(Catalogue::default());
    let code: Value = serde_json::from_str(&contrat.to_json().unwrap()).unwrap();
    let fichier = std::env::var("CONTRAT")
        .unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/openapi.json").to_string());
    let publie: Value = serde_json::from_str(&std::fs::read_to_string(&fichier).unwrap()).unwrap();
    let mut diff = Vec::new();
    differences("", &code, &publie, &mut diff);
    assert!(
        diff.is_empty(),
        "le code et le contrat publié divergent :\n{}\nsi le changement est voulu : cargo run --bin contrat -- --json > openapi.json",
        diff.join("\n")
    );
}
