---
title: "III.6.1 Le catalogue avec axum"
weight: 1
---

# III.6.1 Le catalogue avec axum

## Des routes et des fonctions

Une route associe une méthode et un chemin à une **fonction asynchrone**
ordinaire. Ses paramètres disent ce qu'elle extrait de la requête, et son
type de retour ce qu'elle répond
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/http-boutique/src/lib.rs)) :

```rust
pub fn catalogue(etat: Arc<Catalogue>) -> Router {
    Router::new()
        .route("/produits", get(lister))
        .route("/produits/{id}", get(produit))
        .route("/commandes", post(commander))
        .with_state(etat)
}
```

```rust
async fn produit(
    State(c): State<Arc<Catalogue>>,
    ConnectInfo(client): ConnectInfo<SocketAddr>,
    Path(id): Path<u32>,
) -> Result<Json<Produit>, ErreurApi> {
    c.connexions.lock().unwrap().insert(client);
    let produits = c.produits.lock().unwrap();
    let p = produits.iter().find(|p| p.id == id);
    p.cloned().map(Json).ok_or(ErreurApi::ProduitInconnu(id))
}
```

Les **extracteurs** (`State`, `Path`, `Json`, `Query`, `HeaderMap`,
`ConnectInfo`) font le travail de lecture et de validation **avant**
l'appel : `Path(id): Path<u32>` garantit un entier, `Json<NouvelleCommande>`
un corps conforme au type. Si l'extraction échoue, la fonction n'est pas
appelée, et axum répond lui-même. L'état partagé est un `Arc`, cloné pour
chaque requête ; ici un simple `Mutex` de la bibliothèque standard, tenu
sans `.await` (page [III.5.1](../../tokio/taches/)).

Le `ConnectInfo` sert à compter les connexions TCP, à la [page
III.6.3](../charge/).

## Des erreurs qui ont un statut

L'erreur de l'API est une énumération ; `IntoResponse` dit comment chaque cas
devient une réponse :

```rust
impl IntoResponse for ErreurApi {
    fn into_response(self) -> Response {
        let (statut, message) = match self {
            ErreurApi::ProduitInconnu(id) => {
                (StatusCode::NOT_FOUND, format!("produit {id} inconnu"))
            }
            ErreurApi::StockInsuffisant {
                produit,
                disponible,
            } => (
                StatusCode::CONFLICT,
                format!("stock insuffisant pour le produit {produit} : {disponible} disponibles"),
            ),
        };
        (statut, Json(serde_json::json!({ "erreur": message }))).into_response()
    }
}
```

Une fonction rend `Result<…, ErreurApi>`, et `?` fait le reste (chapitre
II.7). Le `match` est exhaustif : ajouter un cas d'erreur sans lui donner
de statut ne compile pas.

## Huit requêtes

Le programme démarre le serveur sur un port libre, puis l'interroge avec
`reqwest`
([`src/bin/catalogue.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/http-boutique/src/bin/catalogue.rs)).
Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. le catalogue avec axum
-- cargo run --release --bin catalogue
-- GET /produits/1 
   200 OK
   {"id":1,"nom":"Moulin à café","prix_centimes":3490,"stock":1}
-- GET /produits/42 
   404 Not Found
   {"erreur":"produit 42 inconnu"}
-- GET /produits/abc 
   400 Bad Request
   Invalid URL: Cannot parse `abc` to a `u32`
-- POST /commandes {"produit":1,"quantite":1}
   201 Created · Location: /commandes/1001
   {"numero":1001,"total_centimes":3490}
-- POST /commandes {"produit":1,"quantite":1}
   409 Conflict
   {"erreur":"stock insuffisant pour le produit 1 : 0 disponibles"}
-- POST /commandes {"produit":2}
   422 Unprocessable Entity
   Failed to deserialize the JSON body into the target type: missing field `quantite` at line 1 column 13
-- POST /commandes {"produit":2,"quantite":-3}
   422 Unprocessable Entity
   Failed to deserialize the JSON body into the target type: quantite: invalid value: integer `-3`, expected u32 at line 1 column 26
-- DELETE /produits/1 
   405 Method Not Allowed
```

| Statut | Qui répond | Pourquoi |
|---|---|---|
| 200, 201 | la fonction | succès ; 201 avec l'adresse de la ressource créée |
| 404, 409 | `ErreurApi` | erreurs métier |
| 400 | l'extracteur `Path` | `abc` n'est pas un `u32` |
| 422 | l'extracteur `Json` | corps invalide : champ manquant, quantité négative |
| 405 | le routeur | la route existe, pas pour cette méthode |

La quantité négative n'a demandé aucun code : le type `u32` l'exclut, et
serde le dit. Les réponses d'erreur d'axum sont en texte brut ; en
production, on les remplace par du JSON au même format que `ErreurApi`, en
enveloppant l'extracteur (`WithRejection`, ou un extracteur maison).
