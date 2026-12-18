// Refusé à la compilation : la colonne s'appelle prix_centimes.
#[tokio::main]
async fn main() {
    let base = sqlx::PgPool::connect("postgres://").await.unwrap();
    let _ = sqlx::query!("select prix from produit")
        .fetch_all(&base)
        .await;
}
