//! Les routes HTTP du catalogue, documentées dans le contrat OpenAPI.

use crate::domaine::{NouveauProduit, Produit};
use crate::erreurs::{ErreurApi, Probleme};
use axum::extract::{FromRequest, FromRequestParts, Path, State};
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};
use utoipa::{IntoParams, OpenApi};
use utoipa_axum::{router::OpenApiRouter, routes};

/// Le catalogue en mémoire, partagé entre les requêtes.
pub type Catalogue = Arc<RwLock<BTreeMap<String, Produit>>>;

/// `Json`, mais dont les refus sont des `ErreurApi`.
#[derive(FromRequest)]
#[from_request(via(axum::Json), rejection(ErreurApi))]
pub struct Corps<T>(pub T);

/// `Query`, de même.
#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Query), rejection(ErreurApi))]
pub struct Requete<T>(pub T);

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Filtre {
    /// Les trois lettres du rayon, par exemple CAF.
    pub rayon: Option<String>,
    /// De 1 à 100 ; 20 par défaut.
    pub limite: Option<u32>,
}

/// Liste les produits, éventuellement d'un rayon.
#[utoipa::path(get, path = "/produits", params(Filtre),
    responses(
        (status = 200, description = "Les produits, par référence", body = Vec<Produit>),
        (status = 400, description = "Paramètre illisible", body = Probleme, content_type = "application/problem+json"),
        (status = 422, description = "Paramètre invalide", body = Probleme, content_type = "application/problem+json"),
    ))]
async fn lister(
    State(catalogue): State<Catalogue>,
    Requete(filtre): Requete<Filtre>,
) -> Result<axum::Json<Vec<Produit>>, ErreurApi> {
    let limite = filtre.limite.unwrap_or(20);
    if !(1..=100).contains(&limite) {
        return Err(ErreurApi::Validation(vec![crate::domaine::ErreurChamp {
            champ: "limite",
            message: format!("de 1 à 100, reçu {limite}"),
        }]));
    }
    let produits = catalogue
        .read()
        .unwrap()
        .values()
        .filter(|p| {
            filtre
                .rayon
                .as_deref()
                .is_none_or(|r| p.reference.starts_with(r))
        })
        .take(limite as usize)
        .cloned()
        .collect();
    Ok(axum::Json(produits))
}

/// Lit un produit.
#[utoipa::path(get, path = "/produits/{reference}",
    params(("reference" = String, Path, example = "CAF-0042")),
    responses(
        (status = 200, body = Produit),
        (status = 404, body = Probleme, content_type = "application/problem+json"),
    ))]
async fn lire(
    State(catalogue): State<Catalogue>,
    Path(reference): Path<String>,
) -> Result<axum::Json<Produit>, ErreurApi> {
    catalogue
        .read()
        .unwrap()
        .get(&reference)
        .cloned()
        .map(axum::Json)
        .ok_or(ErreurApi::Introuvable(reference))
}

/// Crée un produit.
#[utoipa::path(post, path = "/produits", request_body = NouveauProduit,
    responses(
        (status = 201, description = "Créé ; l'en-tête Location donne son adresse", body = Produit),
        (status = 400, description = "Corps illisible", body = Probleme, content_type = "application/problem+json"),
        (status = 409, description = "Référence déjà prise", body = Probleme, content_type = "application/problem+json"),
        (status = 415, description = "Corps qui n'est pas du JSON", body = Probleme, content_type = "application/problem+json"),
        (status = 422, description = "Champs invalides", body = Probleme, content_type = "application/problem+json"),
    ))]
async fn creer(
    State(catalogue): State<Catalogue>,
    Corps(nouveau): Corps<NouveauProduit>,
) -> Result<impl IntoResponse, ErreurApi> {
    let produit = Produit::try_from(nouveau).map_err(ErreurApi::Validation)?;
    let mut catalogue = catalogue.write().unwrap();
    if catalogue.contains_key(&produit.reference) {
        return Err(ErreurApi::Conflit(produit.reference));
    }
    catalogue.insert(produit.reference.clone(), produit.clone());
    let adresse = format!("/produits/{}", produit.reference);
    Ok((
        StatusCode::CREATED,
        [(header::LOCATION, adresse)],
        axum::Json(produit),
    ))
}

#[derive(OpenApi)]
#[openapi(info(
    title = "Catalogue de la boutique",
    version = "1.0.0",
    description = "Chapitre V.3 de Rust démystifié"
))]
struct Contrat;

/// Le routeur et son contrat, construits ensemble : une route ajoutée sans
/// `#[utoipa::path]` ne compile pas avec `routes!`.
pub fn app(catalogue: Catalogue) -> (axum::Router, utoipa::openapi::OpenApi) {
    let (routeur, contrat) = OpenApiRouter::with_openapi(Contrat::openapi())
        .routes(routes!(lister, creer))
        .routes(routes!(lire))
        .with_state(catalogue)
        .split_for_parts();
    (routeur, contrat)
}
