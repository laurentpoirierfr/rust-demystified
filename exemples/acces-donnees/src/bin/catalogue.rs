//! Applique les migrations, puis utilise les requêtes vérifiées.

use acces_donnees::{MIGRATIONS, ajouter, chiffre_affaires, commander, lire};
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("DATABASE_URL")?;
    let base = PgPoolOptions::new()
        .max_connections(4)
        .connect(&url)
        .await?;

    println!("-- migrations intégrées au binaire");
    for m in MIGRATIONS.iter() {
        println!("   {} {}", m.version, m.description);
    }
    MIGRATIONS.run(&base).await?;
    let appliquees: Vec<(i64, String)> =
        sqlx::query_as("select version, description from _sqlx_migrations order by version")
            .fetch_all(&base)
            .await?;
    println!(
        "   appliquées : {} (table _sqlx_migrations)",
        appliquees.len()
    );
    MIGRATIONS.run(&base).await?;
    println!("   relancées : aucune nouvelle, aucune erreur");

    println!("-- des requêtes vérifiées à la compilation");
    ajouter(&base, "CAF-0042", "Moulin à café", 3490, 2).await?;
    ajouter(&base, "FIL-0007", "Filtres papier", 200, 500).await?;
    println!("   {:?}", lire(&base, "CAF-0042").await?);
    println!("   {:?}", lire(&base, "THE-0001").await?.map(|p| p.nom));
    for (client, r, q) in [
        ("alice", "CAF-0042", 1),
        ("bruno", "CAF-0042", 2),
        ("chloé", "FIL-0007", 10),
    ] {
        println!(
            "   commande de {client}, {q} × {r} : {:?}",
            commander(&base, client, r, q).await?
        );
    }
    println!(
        "   chiffre d'affaires : {:?}",
        chiffre_affaires(&base).await?
    );
    Ok(())
}
