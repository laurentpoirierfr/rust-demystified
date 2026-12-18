---
title: "V.3.2 Des réponses d'erreur"
weight: 2
---

# V.3.2 Des réponses d'erreur

## Valider en rassemblant les erreurs

La validation est une conversion (chapitre V.1) : un `NouveauProduit`,
venu du réseau, devient un `Produit`, ou une liste de **toutes** les
erreurs ([`src/domaine.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/api-boutique/src/domaine.rs)) :

```rust
impl TryFrom<NouveauProduit> for Produit {
    type Error = Vec<ErreurChamp>;
```

S'arrêter à la première erreur obligerait le revendeur à corriger champ
après champ, un aller-retour par champ. Le domaine ne dépend pas du web :
il ne connaît ni axum ni les statuts HTTP.

## Le format des erreurs

Le format *problem details* (RFC 9457, qui remplace la RFC 7807) est le
standard des erreurs d'API HTTP : un objet JSON de type
`application/problem+json`, avec `type` (un identifiant stable, auquel le
client se fie), `title`, `status` et `detail`, plus des champs propres à
l'API ([`src/erreurs.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/api-boutique/src/erreurs.rs)). Une seule énumération
`ErreurApi` regroupe ce que peut rendre un gestionnaire, et son
`IntoResponse` la met en forme ; chaque gestionnaire rend
`Result<_, ErreurApi>` et utilise `?` (chapitre II.7).

Les requêtes sont envoyées au routeur **sans réseau**, par
`tower::ServiceExt::oneshot` : le routeur axum est un service tower, une
fonction asynchrone de la requête vers la réponse
([`src/bin/requetes.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/api-boutique/src/bin/requetes.rs)). Sortie du script
[`demo.sh`](../contrat/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 2. des réponses d'erreur
-- cargo run --bin requetes -- succes
-- POST /produits  {"reference":"CAF-0042","nom":" Moulin à café ","prix_centimes":3490,"stock":12}
   201 Created application/json ; Location: /produits/CAF-0042
…
-- POST /produits  {"reference":"CAF-0042","nom":"Autre moulin","prix_centimes":2990,"stock":3}
   409 Conflict application/problem+json
   {
     "detail": "le produit CAF-0042 existe déjà",
     "status": 409,
     "title": "Produit existant",
     "type": "/problemes/conflit"
   }
```

Une création réussie rend `201 Created` et l'adresse du produit dans
l'en-tête `Location` ; le nom a été rogné par la validation. Une
référence déjà prise rend `409 Conflict`. Quatre champs faux :

```text
-- POST /produits  {"reference":"caf-42","nom":"","prix_centimes":0,"stock":50000}
   422 Unprocessable Entity application/problem+json
   {
     "detail": "4 champ(s) à corriger",
     "erreurs": [
       {
         "champ": "reference",
         "message": "attendu : trois majuscules, un tiret, quatre chiffres"
       },
…
     "status": 422,
     "title": "Données invalides",
     "type": "/problemes/validation"
   }
```

## Les refus de l'extracteur

Avant même le gestionnaire, l'extracteur `Json` d'axum peut refuser la
requête : JSON mal formé, mauvais type, pas d'en-tête `Content-Type`. Par
défaut, il répond en **texte brut** : le revendeur recevrait deux formats
d'erreur. Un extracteur à soi, dérivé de `Json`, convertit ses refus en
`ErreurApi` :

```rust
/// `Json`, mais dont les refus sont des `ErreurApi`.
#[derive(FromRequest)]
#[from_request(via(axum::Json), rejection(ErreurApi))]
pub struct Corps<T>(pub T);
```

```text
-- POST /produits  {"reference":"CAF-0043","nom":"Moulin","prix_centimes":"34,90","stock":1}
   422 Unprocessable Entity application/problem+json
   {
     "detail": "Failed to deserialize the JSON body into the target type: prix_centimes: invalid type: string \"34,90\", expected u64 at line 1 column 62",
…
-- POST /produits  {"reference":"CAF-0043","nom":"Moulin"
   400 Bad Request application/problem+json
…
-- POST /produits  {"reference":"CAF-0043"}
   415 Unsupported Media Type application/problem+json
…
-- GET /produits?limite=beaucoup
   400 Bad Request application/problem+json
```

axum distingue déjà les cas : **400** pour un corps qui n'est pas du JSON,
**415** pour un `Content-Type` absent ou faux, **422** pour un JSON bien
formé qui ne correspond pas au type. L'extracteur garde ces statuts et
change seulement la forme. Le `detail` reprend le message de serde, en
anglais : utile au développeur du revendeur, à ne pas montrer tel quel à un
client final.

| Statut | Sens | Ici |
|---|---|---|
| 400 | la requête ne se lit pas | JSON mal formé, paramètre non numérique |
| 404 | la ressource n'existe pas | référence inconnue |
| 409 | conflit avec l'état actuel | référence déjà prise |
| 415 | format du corps non pris en charge | pas de `Content-Type: application/json` |
| 422 | lisible mais invalide | règle métier, ou type de champ faux |
