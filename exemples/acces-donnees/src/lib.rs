//! Chapitre V.4 : accès aux données avec sqlx.

use sqlx::PgPool;

/// Les migrations du dossier migrations/, incluses dans le binaire.
pub static MIGRATIONS: sqlx::migrate::Migrator = sqlx::migrate!();

#[derive(Debug)]
pub struct Produit {
    pub id: i64,
    pub reference: String,
    pub nom: String,
    pub prix_centimes: i64,
    pub stock: i32,
    pub description: Option<String>,
}

pub async fn ajouter(
    base: &PgPool,
    reference: &str,
    nom: &str,
    prix: i64,
    stock: i32,
) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        "insert into produit (reference, nom, prix_centimes, stock) values ($1, $2, $3, $4) returning id",
        reference,
        nom,
        prix,
        stock
    )
    .fetch_one(base)
    .await
}

pub async fn lire(base: &PgPool, reference: &str) -> sqlx::Result<Option<Produit>> {
    sqlx::query_as!(
        Produit,
        "select id, reference, nom, prix_centimes, stock, description from produit where reference = $1",
        reference
    )
    .fetch_optional(base)
    .await
}

/// Une commande d'un produit : la ligne et la baisse du stock, ensemble ou pas du tout.
pub async fn commander(
    base: &PgPool,
    client: &str,
    reference: &str,
    quantite: i32,
) -> sqlx::Result<Option<i64>> {
    let mut tx = base.begin().await?;
    let produit = sqlx::query!(
        "update produit set stock = stock - $2 where reference = $1 and stock >= $2 returning id, prix_centimes",
        reference,
        quantite
    )
    .fetch_optional(&mut *tx)
    .await?;
    let Some(produit) = produit else {
        return Ok(None); // tx détruite sans commit : annulée
    };
    let commande = sqlx::query_scalar!(
        "insert into commande (client) values ($1) returning id",
        client
    )
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query!(
        "insert into ligne (commande_id, produit_id, quantite, prix_centimes) values ($1, $2, $3, $4)",
        commande,
        produit.id,
        quantite,
        produit.prix_centimes
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Some(commande))
}

/// Le chiffre d'affaires par produit. `sum(bigint)` est un `numeric` en
/// PostgreSQL, et vaut NULL sans ligne : on le convertit, et on dit à sqlx
/// qu'il n'est jamais NULL grâce au coalesce (`as "total!"`).
pub async fn chiffre_affaires(base: &PgPool) -> sqlx::Result<Vec<(String, i64)>> {
    let lignes = sqlx::query!(
        r#"select p.reference, coalesce(sum(l.quantite * l.prix_centimes), 0)::bigint as "total!"
           from produit p left join ligne l on l.produit_id = p.id
           group by p.reference order by p.reference"#
    )
    .fetch_all(base)
    .await?;
    Ok(lignes.into_iter().map(|l| (l.reference, l.total)).collect())
}
