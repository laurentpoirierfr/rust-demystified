---
title: "V.3.1 Le contrat tiré du code"
weight: 1
---

# V.3.1 Le contrat tiré du code

## Écrire le contrat, ou le tirer du code

Un contrat OpenAPI décrit chaque opération d'une API : chemin, paramètres,
corps, réponses possibles et leurs schémas. Deux façons de l'obtenir :

- **le contrat d'abord** : on écrit le YAML à la main, puis le code qui le
  respecte (ou un générateur produit le squelette du serveur) ;
- **le code d'abord** : on annote le code, et le contrat en est tiré.

En Rust, la crate `utoipa` fait la seconde : des macros lisent les types
et les annotations à la compilation. Le contrat ne peut pas oublier un
champ : il vient du type que le gestionnaire désérialise vraiment.

## Les annotations

Un gestionnaire axum ordinaire, plus un attribut qui décrit ses réponses
([`src/routes.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/api-boutique/src/routes.rs)) :

```rust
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
```

Les types des corps dérivent `ToSchema` ; les commentaires `///`
deviennent les descriptions du contrat. Le routeur et le contrat se
construisent ensemble :

```rust
    let (routeur, contrat) = OpenApiRouter::with_openapi(Contrat::openapi())
        .routes(routes!(lister, creer))
        .routes(routes!(lire))
        .with_state(catalogue)
        .split_for_parts();
```

`routes!` exige l'attribut `#[utoipa::path]` : une route ajoutée sans
documentation ne compile pas. Le chemin et la méthode de l'attribut servent
au routage : ils ne peuvent pas diverger du routeur.

## Ce que contient le contrat

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. le contrat tiré du code
-- cargo run --bin contrat
-- Catalogue de la boutique 1.0.0 (OpenAPI 3.1.0)
   GET    /produits              lister   réponses 200 400 422
   POST   /produits              creer    réponses 201 400 409 415 422
   GET    /produits/{reference}  lire     réponses 200 404
   schémas : ErreurChamp, NouveauProduit, Probleme, Produit
   8110 octets de JSON
```

Le schéma du corps de création, dans
[`openapi.json`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/api-boutique/openapi.json) :

```text
-- openapi.json : le schéma NouveauProduit
   {
     "type": "object",
     "description": "Le corps d'une création, tel que le client l'envoie : rien n'est encore vérifié.\nLes règles sont décrites pour le contrat, et vérifiées par `TryFrom`.",
     "required": [
…
       "prix_centimes": {
         "type": "integer",
         "format": "int64",
         "example": 3490,
         "minimum": 1
       },
       "reference": {
         "type": "string",
         "example": "CAF-0042",
         "pattern": "^[A-Z]{3}-[0-9]{4}$"
       },
```

Ce qu'utoipa a déduit seul : les champs obligatoires (aucun n'est une
`Option`), les types et formats (`u64` donne `int64`, `u32` donne
un minimum de 0). Ce qu'il ne peut pas deviner : les **règles métier**.
Le motif de la référence, la longueur du nom, le prix strictement positif
sont écrits deux fois, dans l'attribut `#[schema(...)]` pour le contrat et
dans `TryFrom` pour la vérification (page suivante). C'est la limite du
code d'abord : une règle documentée n'est pas une règle vérifiée. Les
crates `validator` et `garde` vérifient des règles écrites en
attributs, et certaines intégrations les reportent dans le contrat.

Le contrat se publie tel quel : `utoipa-swagger-ui` ou `utoipa-scalar`
le servent avec une page de documentation interactive, et les revendeurs
en tirent leur client avec `openapi-generator`, dans leur langage.
