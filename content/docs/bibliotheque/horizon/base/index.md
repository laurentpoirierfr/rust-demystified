---
title: "III.9.2 sqlx et PostgreSQL"
weight: 2
---

# III.9.2 sqlx et PostgreSQL

## Trois approches

| Crate | Approche |
|---|---|
| **sqlx** | du SQL écrit à la main, asynchrone, vérifiable à la compilation |
| `diesel` | un constructeur de requêtes typé, le schéma décrit en Rust |
| `sea-orm` | un ORM, au-dessus de sqlx |
| `tokio-postgres` | le pilote seul, sans réserve de connexions (III.8.3) |

sqlx garde le SQL tel quel, ce qui convient à qui le connaît, et ajoute ce
qui manque au pilote : une **réserve de connexions**, des transactions, la
conversion des lignes en structures.

## Des lignes typées

([`src/bin/stock_sqlx.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/horizon/src/bin/stock_sqlx.rs))
`#[derive(FromRow)]` associe chaque colonne au champ du même nom :

```rust
    let produits: Vec<Produit> =
        sqlx::query_as("select id, reference, nom, stock from produit order by id")
            .fetch_all(&base)
            .await?;
```

Le script lance PostgreSQL 18 dans un conteneur jetable. Sortie du script
[`demo.sh`](../outils/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 2. sqlx et PostgreSQL
-- PostgreSQL 18.7 dans un conteneur, port 55439
-- cargo run --release --bin stock_sqlx
-- query_as : des lignes typées
   Produit { id: 1, reference: "CAF-0042", nom: "Moulin à café", stock: 1 }
   Produit { id: 2, reference: "CAF-0007", nom: "Filtres papier", stock: 500 }
```

## Des paramètres liés

Les valeurs ne sont jamais collées dans le texte de la requête : `$1` est un
paramètre, envoyé à part, que PostgreSQL ne peut pas interpréter comme du
SQL.

```rust
    let n: i64 = sqlx::query_scalar("select count(*) from produit where reference = $1")
        .bind(saisie)
        .fetch_one(&base)
        .await?;
```

```text
-- un paramètre lié n'est jamais du SQL
   reference = "x' or '1'='1" : 0 produit
```

La saisie malveillante est cherchée comme une référence, et n'en trouve
aucune. L'injection SQL n'est pas possible tant qu'on n'assemble pas la
requête avec `format!`.

## Les types, vérifiés à l'exécution… ou à la compilation

Une structure dont le champ `stock` est un `i64`, sur une colonne `int`
(32 bits) :

```text
-- un type Rust qui ne correspond pas à la colonne
   error occurred while decoding column "stock": mismatched types; Rust type `i64` (as SQL type `INT8`) is not compatible with SQL type `INT4`
```

sqlx refuse plutôt que de convertir au hasard, mais à l'exécution. Les
macros `query!` et `query_as!` font mieux : à la **compilation**, elles
envoient la requête à une base de développement (`DATABASE_URL`), qui
renvoie les types des paramètres et des colonnes, et le compilateur vérifie
le code Rust contre eux. Une colonne renommée, un type changé, une faute de
frappe dans le SQL deviennent des erreurs de compilation. Pour compiler sans
base (en CI), `cargo sqlx prepare` enregistre ces types dans un dossier
`.sqlx` versionné. Cet exemple ne les utilise pas, pour compiler sans base.

## Une transaction

```rust
async fn reserver(base: &PgPool, reference: &str) -> sqlx::Result<bool> {
    let mut tx = base.begin().await?;
    let stock: Option<i32> =
        sqlx::query_scalar("select stock from produit where reference = $1 for update")
            .bind(reference)
            .fetch_optional(&mut *tx)
            .await?;
    let reserve = matches!(stock, Some(s) if s > 0);
    if reserve {
        sqlx::query("update produit set stock = stock - 1 where reference = $1")
            .bind(reference)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(reserve)
}
```

`for update` verrouille la ligne jusqu'à la fin de la transaction : les
autres attendent, puis lisent le stock à jour. Si la fonction sort par `?`
avant `commit`, la transaction est **annulée** à la destruction de `tx`
(chapitre II.3 : `Drop`) ; on ne peut pas oublier le `rollback`.

```text
-- 20 commandes simultanées pour le dernier moulin, 10 connexions
   1 acceptée, stock final 0, en 28 ms ; connexions ouvertes : 10
```

Vingt tâches se partagent les dix connexions de la réserve : les dix
suivantes attendent qu'une connexion se libère. Une seule commande obtient
le moulin.
