// Refusé à la compilation : description peut être NULL.
#[tokio::main]
async fn main() {
    let base = sqlx::PgPool::connect("postgres://").await.unwrap();
    let p = sqlx::query!("select nom, description from produit")
        .fetch_one(&base)
        .await
        .unwrap();
    let nom: String = p.nom;
    let description: String = p.description;
    println!("{nom} {description}");
}
