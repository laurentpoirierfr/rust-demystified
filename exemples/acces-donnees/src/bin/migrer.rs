//! Applique les migrations d'un dossier lu à l'exécution, et dit ce qui s'est passé.
//!   migrer <dossier>

use sqlx::migrate::Migrator;
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dossier = std::env::args().nth(1).ok_or("usage : migrer <dossier>")?;
    let base = sqlx::PgPool::connect(&std::env::var("DATABASE_URL")?).await?;
    let migrateur = Migrator::new(Path::new(&dossier)).await?;
    match migrateur.run(&base).await {
        Ok(()) => println!("   ok"),
        Err(e) => println!("   erreur : {e}"),
    }
    let appliquees: Vec<(i64, String, bool)> = sqlx::query_as(
        "select version, description, success from _sqlx_migrations order by version",
    )
    .fetch_all(&base)
    .await?;
    for (version, description, succes) in appliquees {
        println!(
            "   appliquée : {version} {description}{}",
            if succes { "" } else { " (échec)" }
        );
    }
    Ok(())
}
