//! sqlx sur PostgreSQL : une réserve de connexions, des lignes typées, des
//! paramètres liés, une transaction, et une erreur de type à l'exécution.

use sqlx::postgres::PgPoolOptions;
use sqlx::{FromRow, PgPool};
use std::time::Instant;

#[derive(Debug, FromRow)]
#[allow(dead_code)] // les champs sont lus par Debug
struct Produit {
    id: i32,
    reference: String,
    nom: String,
    stock: i32,
}

#[derive(Debug, FromRow)]
#[allow(dead_code)]
struct ProduitFaux {
    id: i32,
    stock: i64,
}

/// Réserve une unité, dans une transaction, en verrouillant la ligne.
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

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let base = PgPoolOptions::new()
        .max_connections(10)
        .connect(&url)
        .await?;
    sqlx::raw_sql(
        "drop table if exists produit;
         create table produit (id int primary key, reference text unique not null,
                               nom text not null, stock int not null check (stock >= 0));
         insert into produit values (1, 'CAF-0042', 'Moulin à café', 1),
                                    (2, 'CAF-0007', 'Filtres papier', 500);",
    )
    .execute(&base)
    .await?;

    println!("-- query_as : des lignes typées");
    let produits: Vec<Produit> =
        sqlx::query_as("select id, reference, nom, stock from produit order by id")
            .fetch_all(&base)
            .await?;
    for p in &produits {
        println!("   {p:?}");
    }

    println!("-- un paramètre lié n'est jamais du SQL");
    let saisie = "x' or '1'='1";
    let n: i64 = sqlx::query_scalar("select count(*) from produit where reference = $1")
        .bind(saisie)
        .fetch_one(&base)
        .await?;
    println!("   reference = {saisie:?} : {n} produit");

    println!("-- un type Rust qui ne correspond pas à la colonne");
    let faux = sqlx::query_as::<_, ProduitFaux>("select id, stock from produit")
        .fetch_all(&base)
        .await;
    println!("   {}", faux.unwrap_err());

    println!("-- 20 commandes simultanées pour le dernier moulin, 10 connexions");
    let debut = Instant::now();
    let taches: Vec<_> = (0..20)
        .map(|_| {
            let base = base.clone();
            tokio::spawn(async move { reserver(&base, "CAF-0042").await })
        })
        .collect();
    let mut acceptees = 0;
    for t in taches {
        if t.await.unwrap()? {
            acceptees += 1;
        }
    }
    let stock: i32 = sqlx::query_scalar("select stock from produit where id = 1")
        .fetch_one(&base)
        .await?;
    println!(
        "   {acceptees} acceptée, stock final {stock}, en {} ms ; connexions ouvertes : {}",
        debut.elapsed().as_millis(),
        base.size()
    );
    Ok(())
}
