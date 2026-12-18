//! Les erreurs de l'API, et leur forme sur le réseau : un « problem details »
//! (RFC 9457), de type `application/problem+json`.

use crate::domaine::ErreurChamp;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

/// Ce que le client reçoit en cas d'erreur.
#[derive(Debug, Serialize, ToSchema)]
pub struct Probleme {
    /// Identifie le genre d'erreur ; un client s'y fie, pas au texte.
    #[serde(rename = "type")]
    #[schema(example = "/problemes/validation")]
    pub genre: String,
    #[schema(example = "Données invalides")]
    pub title: String,
    #[schema(example = 422)]
    pub status: u16,
    pub detail: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub erreurs: Vec<ErreurChamp>,
}

/// Toutes les erreurs que peut rendre un gestionnaire.
#[derive(Debug)]
pub enum ErreurApi {
    Validation(Vec<ErreurChamp>),
    Introuvable(String),
    Conflit(String),
    /// Le corps ou les paramètres ne se lisent pas : JSON mal formé, mauvais type…
    Illisible(StatusCode, String),
}

impl ErreurApi {
    fn probleme(self) -> Probleme {
        let (status, genre, title, detail, erreurs) = match self {
            ErreurApi::Validation(e) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation",
                "Données invalides",
                format!("{} champ(s) à corriger", e.len()),
                e,
            ),
            ErreurApi::Introuvable(r) => (
                StatusCode::NOT_FOUND,
                "introuvable",
                "Produit introuvable",
                format!("aucun produit {r}"),
                vec![],
            ),
            ErreurApi::Conflit(r) => (
                StatusCode::CONFLICT,
                "conflit",
                "Produit existant",
                format!("le produit {r} existe déjà"),
                vec![],
            ),
            ErreurApi::Illisible(status, detail) => {
                (status, "illisible", "Requête illisible", detail, vec![])
            }
        };
        Probleme {
            genre: format!("/problemes/{genre}"),
            title: title.to_string(),
            status: status.as_u16(),
            detail,
            erreurs,
        }
    }
}

impl IntoResponse for ErreurApi {
    fn into_response(self) -> Response {
        let p = self.probleme();
        let status = StatusCode::from_u16(p.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        (
            status,
            [(header::CONTENT_TYPE, "application/problem+json")],
            axum::Json(p),
        )
            .into_response()
    }
}

/// Les refus de l'extracteur `Json` d'axum deviennent des problèmes, avec le
/// même statut (400, 415 ou 422) mais au format de l'API.
impl From<JsonRejection> for ErreurApi {
    fn from(r: JsonRejection) -> Self {
        ErreurApi::Illisible(r.status(), r.body_text())
    }
}

impl From<QueryRejection> for ErreurApi {
    fn from(r: QueryRejection) -> Self {
        ErreurApi::Illisible(r.status(), r.body_text())
    }
}
