//! Chaque test reçoit une base neuve, migrée et remplie par la fixture :
//! les tests s'exécutent en parallèle sans se gêner.
//! Ils demandent un PostgreSQL (DATABASE_URL) : cargo test -- --ignored

use acces_donnees::{chiffre_affaires, commander, lire};
use sqlx::PgPool;

#[sqlx::test(fixtures("catalogue"))]
#[ignore = "demande un PostgreSQL (DATABASE_URL)"]
async fn commander_baisse_le_stock(base: PgPool) -> sqlx::Result<()> {
    let base_courante: String = sqlx::query_scalar("select current_database()")
        .fetch_one(&base)
        .await?;
    println!("commander_baisse_le_stock : base {base_courante}");
    assert!(commander(&base, "alice", "FIL-0007", 10).await?.is_some());
    assert_eq!(lire(&base, "FIL-0007").await?.unwrap().stock, 490);
    Ok(())
}

#[sqlx::test(fixtures("catalogue"))]
#[ignore = "demande un PostgreSQL (DATABASE_URL)"]
async fn sans_stock_rien_n_est_ecrit(base: PgPool) -> sqlx::Result<()> {
    let base_courante: String = sqlx::query_scalar("select current_database()")
        .fetch_one(&base)
        .await?;
    println!("sans_stock_rien_n_est_ecrit : base {base_courante}");
    assert!(commander(&base, "bruno", "CAF-0042", 2).await?.is_none());
    let commandes: i64 = sqlx::query_scalar!(r#"select count(*) as "n!" from commande"#)
        .fetch_one(&base)
        .await?;
    assert_eq!(commandes, 0);
    assert_eq!(lire(&base, "CAF-0042").await?.unwrap().stock, 1);
    Ok(())
}

#[sqlx::test(fixtures("catalogue"))]
#[ignore = "demande un PostgreSQL (DATABASE_URL)"]
async fn vingt_clients_pour_le_dernier_moulin(base: PgPool) -> sqlx::Result<()> {
    let base_courante: String = sqlx::query_scalar("select current_database()")
        .fetch_one(&base)
        .await?;
    println!("vingt_clients_pour_le_dernier_moulin : base {base_courante}");
    let mut taches = tokio::task::JoinSet::new();
    for i in 0..20 {
        let base = base.clone();
        taches.spawn(async move { commander(&base, &format!("client-{i}"), "CAF-0042", 1).await });
    }
    let mut acceptees = 0;
    while let Some(r) = taches.join_next().await {
        if r.unwrap()?.is_some() {
            acceptees += 1;
        }
    }
    assert_eq!(acceptees, 1);
    assert_eq!(lire(&base, "CAF-0042").await?.unwrap().stock, 0);
    assert_eq!(
        chiffre_affaires(&base).await?[0],
        ("CAF-0042".to_string(), 3490)
    );
    Ok(())
}
