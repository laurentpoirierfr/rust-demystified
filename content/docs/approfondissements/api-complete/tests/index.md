---
title: "V.3.3 Les tests"
weight: 3
---

# V.3.3 Les tests

## Tester le routeur sans réseau

`oneshot`, vu à la page précédente, sert aussi aux tests : pas de port à
ouvrir, pas de serveur à attendre, et chaque test a son propre catalogue
([`tests/api.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/api-boutique/tests/api.rs)). Un test en table vérifie que
**chaque** erreur est un *problem details* :

```rust
    for (methode, uri, corps, attendu) in cas {
        let (s, type_, p) = appel(&routeur, methode, uri, corps).await;
        assert_eq!(s, attendu, "{methode} {uri}");
        assert_eq!(type_, "application/problem+json", "{methode} {uri}");
        assert_eq!(p["status"], attendu.as_u16(), "{methode} {uri}");
        assert!(p["type"].as_str().unwrap().starts_with("/problemes/"));
    }
```

Sortie du script [`demo.sh`](../contrat/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. les tests
-- cargo test -- --test-threads=1
   test domaine::tests::le_nom_est_rogne ... ok
   test domaine::tests::un_nom_de_81_caracteres_est_refuse ... ok
   test chaque_erreur_est_un_probleme ... ok
   test creer_puis_lire ... ok
   test la_validation_rapporte_tous_les_champs ... ok
   test le_contrat_publie_correspond_au_code ... ok
```

Les tests du domaine, dans `src/domaine.rs`, n'ont besoin ni d'axum ni de
Tokio : la règle des 80 caractères (comptés en caractères, pas en octets :
« é » en prend deux) se teste en appelant `TryFrom`.

## Garder le contrat publié d'accord avec le code

Le contrat est tiré du code, mais les revendeurs utilisent le fichier
**publié**, `openapi.json`, versionné avec le code. Si un développeur
renomme un champ, le code change, le contrat tiré du code aussi, et le
fichier publié ne suit pas : les clients des revendeurs cassent en
production. Un test compare les deux :

```rust
#[test]
fn le_contrat_publie_correspond_au_code() {
    let (_, contrat) = app(Catalogue::default());
    let code: Value = serde_json::from_str(&contrat.to_json().unwrap()).unwrap();
```

La démonstration simule le désaccord : le contrat publié appelle le champ
`prix`, le code `prix_centimes`.

```text
-- CONTRAT=publie.json cargo test le_contrat   (le contrat publié dit « prix »)
thread 'le_contrat_publie_correspond_au_code' (…) panicked at api-boutique/tests/api.rs:136:5:
le code et le contrat publié divergent :
seulement dans le code    : /components/schemas/NouveauProduit/properties/prix_centimes
seulement dans le contrat : /components/schemas/NouveauProduit/properties/prix
valeur différente         : /components/schemas/NouveauProduit/required
seulement dans le code    : /components/schemas/Produit/properties/prix_centimes
seulement dans le contrat : /components/schemas/Produit/properties/prix
valeur différente         : /components/schemas/Produit/required
si le changement est voulu : cargo run --bin contrat -- --json > openapi.json
```

Le test nomme chaque différence par son chemin dans le document. Si le
changement est voulu, on régénère le fichier, et la différence apparaît
dans la revue de code : un renommage de champ devient une décision visible,
qu'on peut refuser ou annoncer aux revendeurs avec une nouvelle version de
l'API. Des outils comme `oasdiff` classent ensuite les différences entre
deux versions d'un contrat, compatibles ou cassantes.

## Ce qu'il faut retenir du chapitre

- **Tirer le contrat du code** avec utoipa : `routes!` refuse une route
  non documentée, et les schémas viennent des types réels.
- **Les règles métier** ne se devinent pas : décrites dans `#[schema]`
  pour le contrat, vérifiées dans `TryFrom` ; deux écritures à garder
  d'accord.
- **Valider en rassemblant** : une réponse 422 liste les 4 champs faux.
- **Une seule forme d'erreur**, *problem details* (RFC 9457), y compris
  pour les refus de l'extracteur `Json`, repris par un extracteur dérivé.
- **Tester sans réseau** avec `tower::ServiceExt::oneshot`.
- **Comparer le contrat publié au code** dans un test : un renommage
  devient une différence nommée, à décider en revue.
