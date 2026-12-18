//! Le même scénario, servi par l'adaptateur HTTP, avec les adaptateurs en
//! mémoire ou PostgreSQL : seul l'assemblage change.
//!   scenario memoire
//!   DATABASE_URL=… scenario postgres

use axum::body::Body;
use axum::http::{Request, header};
use hexa_domaine::{Catalogue, Commandes, PasserCommande};
use hexa_service::http::routeur;
use hexa_service::memoire::{JournalNotifications, MemoireCatalogue, MemoireCommandes};
use hexa_service::postgres::{MIGRATIONS, PgCatalogue, PgCommandes};
use http_body_util::BodyExt;
use std::sync::Arc;
use tower::ServiceExt;

const PRODUITS: [(&str, u64, u32); 2] = [("CAF-0042", 3490, 1), ("FIL-0007", 200, 500)];

async fn jouer<C, R>(cas: PasserCommande<C, R, JournalNotifications>)
where
    C: Catalogue + Send + Sync + 'static,
    R: Commandes + Send + Sync + 'static,
{
    let cas = Arc::new(cas);
    let app = routeur(Arc::clone(&cas));
    let demandes = [
        r#"{"client":"alice","lignes":[{"reference":"CAF-0042","quantite":1},{"reference":"FIL-0007","quantite":10}]}"#,
        r#"{"client":"bruno","lignes":[{"reference":"FIL-0007","quantite":10},{"reference":"CAF-0042","quantite":1}]}"#,
        r#"{"client":"chloé","lignes":[{"reference":"THE-0001","quantite":1}]}"#,
        r#"{"client":"david","lignes":[]}"#,
    ];
    for corps in demandes {
        let req = Request::post("/commandes")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(corps))
            .unwrap();
        let r = app.clone().oneshot(req).await.unwrap();
        let statut = r.status();
        let octets = r.into_body().collect().await.unwrap().to_bytes();
        let client = corps.split('"').nth(3).unwrap();
        println!(
            "   POST /commandes ({client:<5}) → {statut} {}",
            String::from_utf8_lossy(&octets)
        );
    }
    for (r, _, _) in PRODUITS {
        let (_, stock) = cas.catalogue.prix_et_stock(r).await.unwrap().unwrap();
        println!("   stock {r} : {stock}");
    }
    for message in cas.notifications.0.lock().unwrap().iter() {
        println!("   notification {message}");
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    match std::env::args().nth(1).as_deref() {
        Some("memoire") => {
            println!("-- adaptateurs en mémoire");
            let cas = PasserCommande {
                catalogue: MemoireCatalogue::avec(&PRODUITS),
                commandes: MemoireCommandes::default(),
                notifications: JournalNotifications::default(),
            };
            jouer(cas).await;
        }
        Some("postgres") => {
            println!("-- adaptateurs PostgreSQL");
            let base = sqlx::PgPool::connect(&std::env::var("DATABASE_URL")?).await?;
            MIGRATIONS.run(&base).await?;
            let catalogue = PgCatalogue(base.clone());
            for (r, p, s) in PRODUITS {
                catalogue.ajouter(r, p, s).await?;
            }
            let cas = PasserCommande {
                catalogue,
                commandes: PgCommandes(base),
                notifications: JournalNotifications::default(),
            };
            jouer(cas).await;
        }
        _ => return Err("usage : scenario memoire|postgres".into()),
    }
    Ok(())
}
