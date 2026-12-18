// Refusé à la compilation : prix_centimes est un bigint (64 bits), qu'un i32
// ne peut pas recevoir sans perte. L'inverse, un int dans un i64, est accepté.
struct Prix {
    reference: String,
    prix_centimes: i32,
}

#[tokio::main]
async fn main() {
    let base = sqlx::PgPool::connect("postgres://").await.unwrap();
    let p = sqlx::query_as!(Prix, "select reference, prix_centimes from produit")
        .fetch_all(&base)
        .await
        .unwrap();
    println!("{} {}", p[0].reference, p[0].prix_centimes);
}
