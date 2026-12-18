// Refusé à la compilation : sum(bigint) est un numeric en PostgreSQL.
#[tokio::main]
async fn main() {
    let base = sqlx::PgPool::connect("postgres://").await.unwrap();
    let r = sqlx::query!("select sum(prix_centimes) as total from produit")
        .fetch_one(&base)
        .await
        .unwrap();
    println!("{:?}", r.total);
}
