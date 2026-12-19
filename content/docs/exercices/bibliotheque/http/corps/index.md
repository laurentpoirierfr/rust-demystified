---
title: "VI.23.2 Ajouter une ligne au panier"
weight: 2
---

# VI.23.2 Ajouter une ligne au panier

*Reprend le chapitre [III.6 HTTP](../../../../bibliotheque/http/) · extracteur `Json`, 415, 400, 422, 201*

## L'énoncé

Écrire `routeur(panier) -> Router` avec `POST /panier/lignes`, qui lit `{"reference": …, "quantite": …}`, refuse une quantité nulle ou supérieure à 99 avec 422, et rend 201 quand la ligne est ajoutée. Vérifier les statuts que rend axum avant même d'appeler le gestionnaire.

## Les tests à faire passer

Ils sont dans [`src/vi23_http/corps.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi23_http/corps.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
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
```

{{% details title="Un indice" %}}
L'extracteur `Json<NouvelleLigne>` est le dernier paramètre : c'est lui qui consomme le corps. Un `Err((StatusCode, String))` est déjà une réponse.
{{% /details %}}

{{% details title="La solution" %}}
```rust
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
```

Le test parcourt quatre refus. Sans `Content-Type: application/json`, axum répond 415 sans lire le corps ; un JSON tronqué donne 400 ; une quantité de -1, qui ne tient pas dans un `u32`, donne 422, sans que le gestionnaire soit appelé. Seule la quantité nulle passe la désérialisation et est refusée par le gestionnaire, avec le même statut 422 et un message métier. Aucune ligne refusée n'est arrivée dans le panier. Pour un format d'erreur JSON uniforme sur ces refus aussi, on enveloppe l'extracteur (chapitre III.6).

Sortie du script [`demo.sh`](../fiche/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi23_http::corps::
   test vi23_http::corps::tests::chaque_faute_son_statut ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
