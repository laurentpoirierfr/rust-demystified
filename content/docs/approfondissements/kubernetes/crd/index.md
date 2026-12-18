---
title: "V.14.2 Une ressource Vitrine"
weight: 2
---

# V.14.2 Une ressource Vitrine

## Définir une ressource en Rust

Kubernetes accepte des ressources nouvelles, déclarées par une
**CustomResourceDefinition** (CRD) : un nom, une version, et un schéma
OpenAPI qui décrit les champs. Écrire ce schéma à la main est long et se
désynchronise du code. Avec kube, on écrit le type Rust, et la macro
`CustomResource` génère la CRD ([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/kubernetes/src/lib.rs)) :

```rust
#[derive(CustomResource, Deserialize, Serialize, Clone, Debug, JsonSchema)]
#[kube(
    group = "boutique.exemple",
    version = "v1",
    kind = "Vitrine",
    namespaced,
    status = "VitrineStatus",
    shortname = "vit"
)]
#[kube(printcolumn = r#"{"name":"Prêtes","type":"integer","jsonPath":".status.pretes"}"#)]
pub struct VitrineSpec {
    /// Nombre de répliques du service.
    #[schemars(range(min = 1, max = 10))]
    pub repliques: i32,
    /// Étiquette de l'image localhost/cicd (chapitre V.13).
    pub version: String,
}
```

La macro crée le type `Vitrine` (métadonnées, `spec`, `status`), et
`schemars` en tire le schéma, commentaires compris. Sortie du script
[`demo.sh`](../client/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- CustomResourceDefinition générée par #[derive(CustomResource)]
   nom vitrines.boutique.exemple, portée Namespaced, nom court ["vit"]
   schéma de spec : {"description":"Ce que l'équipe décrit : combien de répliques, quelle version.","properties":{"repliques":{"description":"Nombre de répliques du service.","format":"int32","maximum":10.0,"minimum":1.0,"type":"integer"},"version":{"description":"Étiquette de l'image localhost/cicd (chapitre V.13).","type":"string"}},"required":["repliques","version"],"type":"object"}
```

Les commentaires `///` deviennent les descriptions que `kubectl explain
vitrine.spec` affichera ; les deux champs sans `Option` sont
obligatoires ; l'attribut `range` devient `minimum` et `maximum`.

## Le serveur valide

La CRD installée, le serveur d'API sert `/apis/boutique.exemple/v1`
comme n'importe quelle API de Kubernetes, et **valide** chaque objet avec
le schéma, avant de l'enregistrer :

```text
-- définition installée et établie : l'API /apis/boutique.exemple/v1 existe
   repliques  2 : acceptée
   repliques 50 : refusée, 422 Invalid : Vitrine.boutique.exemple "essai" is invalid: spec.repliques: Invalid value: 50: spec.repliques in body should be less than or equal to 10
   repliques  0 : refusée, 422 Invalid : Vitrine.boutique.exemple "essai" is invalid: spec.repliques: Invalid value: 0: spec.repliques in body should be greater than or equal to 1
```

L'erreur arrive à celui qui écrit, avec le champ en cause, au moment du
`kubectl apply` : l'opérateur n'aura jamais à traiter une vitrine de
50 répliques. C'est le principe des types du chapitre V.1 (valider à
la frontière, une fois pour toutes) appliqué à une API : la règle est dans le type
Rust, et le serveur d'API la fait respecter pour tous les clients, même
ceux qui ne sont pas écrits en Rust.

## Faire évoluer la ressource

Une CRD a des versions (`v1`, `v2`…) comme un paquet protobuf (chapitre
V.10). Ajouter un champ optionnel est compatible ; renommer ou supprimer un
champ demande une nouvelle version, servie en même temps que l'ancienne,
avec un **webhook de conversion** entre les deux. Le plus simple reste de
réfléchir aux noms avant la première version publiée.
