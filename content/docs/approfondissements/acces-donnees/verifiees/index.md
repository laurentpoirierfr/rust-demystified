---
title: "V.4.1 Des requêtes vérifiées à la compilation"
weight: 1
---

# V.4.1 Des requêtes vérifiées à la compilation

## Le compilateur interroge la base

Les macros `query!`, `query_as!` et `query_scalar!` de sqlx font ce
qu'aucun compilateur ne fait seul : à la compilation, elles envoient chaque
requête à une **base de développement** (`DATABASE_URL`), lui demandent de
la préparer sans l'exécuter, et lisent les types de ses paramètres et de
ses colonnes. Le code Rust est ensuite vérifié contre ces types
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/acces-donnees/src/lib.rs)) :

```rust
pub async fn lire(base: &PgPool, reference: &str) -> sqlx::Result<Option<Produit>> {
    sqlx::query_as!(
        Produit,
        "select id, reference, nom, prix_centimes, stock, description from produit where reference = $1",
        reference
    )
```

Pas de `#[derive(FromRow)]` ni de `bind` : la macro sait que `$1` est un
`text`, et que `description` peut être `NULL`, donc une `Option<String>`.
La base de développement a reçu les migrations du projet ; la démonstration
démarre PostgreSQL 18 dans un conteneur et les applique avec `psql`.
Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. des requêtes vérifiées à la compilation
-- PostgreSQL 18.7 dans un conteneur, port 55440
-- psql -d dev < migrations/*.sql  (la base de développement, contre laquelle on compile)
   3 migrations appliquées
```

## Ce que le compilateur refuse

Quatre programmes
([`demonstrations/`](https://github.com/laurentpoirierfr/rust-demystified/tree/main/exemples/acces-donnees/demonstrations)), quatre erreurs qui, sans les
macros, ne seraient apparues qu'à l'exécution. Une faute de frappe dans le
SQL :

```text
-- DATABASE_URL=…/dev cargo build --example colonne_inconnue
error: error returned from database: column "prix" does not exist at line …
 --> acces-donnees/demonstrations/colonne_inconnue.rs:5:13
  |
5 |     let _ = sqlx::query!("select prix from produit")
  |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Un champ trop étroit pour la colonne : `prix_centimes` est un `bigint`.

```text
-- DATABASE_URL=…/dev cargo build --example mauvais_type
error[E0277]: the trait bound `i32: From<i64>` is not satisfied
  --> acces-donnees/demonstrations/mauvais_type.rs:11:13
…
   = note: required for `i64` to implement `Into<i32>`
```

La macro lit la colonne dans son type exact, puis la convertit par `Into`
vers le type du champ. Un `int` reçu dans un `i64` est donc accepté, il
s'élargit sans perte ; un `bigint` dans un `i32` est refusé, il pourrait
être tronqué. C'est la règle de `From` (chapitre V.1), appliquée aux
colonnes.

Une colonne qui peut être `NULL` :

```text
-- DATABASE_URL=…/dev cargo build --example colonne_nullable
error[E0308]: mismatched types
  --> acces-donnees/demonstrations/colonne_nullable.rs:10:31
   |
10 |     let description: String = p.description;
   |                      ------   ^^^^^^^^^^^^^ expected `String`, found `Option<String>`
```

Et un type que le programme ne sait pas lire :

```text
-- DATABASE_URL=…/dev cargo build --example somme_numeric
error: SQLx feature `bigdecimal` required for type NUMERIC of column #1 ("total")
```

En PostgreSQL, `sum` d'un `bigint` est un `numeric`, pour ne pas
déborder, et vaut `NULL` sur zéro ligne. Le chiffre d'affaires de
`src/lib.rs` le convertit, et dit à sqlx qu'il n'est jamais `NULL` grâce
au `coalesce`, par le suffixe `!` de l'alias :

```rust
        r#"select p.reference, coalesce(sum(l.quantite * l.prix_centimes), 0)::bigint as "total!"
```

Pour la nullabilité, sqlx demande à PostgreSQL ; quand PostgreSQL ne sait
pas (une expression, une jointure externe), sqlx suppose `Option`, et les
suffixes `!` (jamais nul) et `?` (peut-être nul) corrigent son avis.

## Compiler sans base

La CI, ou un collègue sans base démarrée, doit pouvoir compiler. En mode
connecté, si `SQLX_OFFLINE_DIR` est défini, les macros enregistrent ce
qu'elles ont appris, un fichier JSON par requête ; `cargo sqlx prepare`
(l'outil `sqlx-cli`) le fait pour tout le projet. Le dossier `.sqlx` est
versionné. Sans `DATABASE_URL`, ou avec `SQLX_OFFLINE=true`, les macros
le lisent :

```text
-- le cache hors ligne : 7 requêtes dans .sqlx
-- SQLX_OFFLINE=true cargo build  (sans base)
   ok
-- SQLX_OFFLINE=true cargo build --example colonne_inconnue
error: `SQLX_OFFLINE=true` but there is no cached data for this query, run `cargo sqlx prepare` to update the query cache or unset `SQLX_OFFLINE`
```

## Le piège du cache

Le cache décrit le schéma **au moment où il a été produit**. Si la base
change :

```text
-- la base de développement change : alter table produit rename column nom to libelle
-- DATABASE_URL=…/dev cargo build
      1 error: could not compile `acces-donnees` (lib) due to 2 previous errors
      1 error: error returned from database: column "nom" does not exist at line …
      1 error: error returned from database: column "nom" of relation "produit" does not exist at line …
-- SQLX_OFFLINE=true cargo build
   ok : le cache décrit encore l'ancien schéma
```

En mode connecté, les deux requêtes qui utilisent `nom` sont refusées. Hors
ligne, tout compile : le cache ment. La vérification à la compilation ne
vaut que si le cache suit les migrations. La CI doit donc démarrer une base,
appliquer les migrations, et lancer `cargo sqlx prepare --check`, qui
échoue si le cache n'est plus à jour.
