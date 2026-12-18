//! Adaptateurs PostgreSQL. Les erreurs de sqlx ne sortent pas d'ici : elles
//! deviennent des `ErreurInfra`, et le domaine ne voit jamais sqlx.

use hexa_domaine::{Catalogue, Commande, Commandes, ErreurInfra};
use sqlx::PgPool;

pub static MIGRATIONS: sqlx::migrate::Migrator = sqlx::migrate!();

fn infra(e: sqlx::Error) -> ErreurInfra {
    ErreurInfra(format!("base de données : {e}"))
}

pub struct PgCatalogue(pub PgPool);

impl PgCatalogue {
    pub async fn ajouter(&self, reference: &str, prix: u64, stock: u32) -> sqlx::Result<()> {
        sqlx::query("insert into produit (reference, prix_centimes, stock) values ($1, $2, $3)")
            .bind(reference)
            .bind(prix as i64)
            .bind(stock as i32)
            .execute(&self.0)
            .await?;
        Ok(())
    }
}

impl Catalogue for PgCatalogue {
    async fn prix_et_stock(&self, reference: &str) -> Result<Option<(u64, u32)>, ErreurInfra> {
        let ligne: Option<(i64, i32)> =
            sqlx::query_as("select prix_centimes, stock from produit where reference = $1")
                .bind(reference)
                .fetch_optional(&self.0)
                .await
                .map_err(infra)?;
        Ok(ligne.map(|(p, s)| (p as u64, s as u32)))
    }

    async fn reserver(&self, reference: &str, quantite: u32) -> Result<bool, ErreurInfra> {
        let r = sqlx::query(
            "update produit set stock = stock - $2 where reference = $1 and stock >= $2",
        )
        .bind(reference)
        .bind(quantite as i32)
        .execute(&self.0)
        .await
        .map_err(infra)?;
        Ok(r.rows_affected() == 1)
    }

    async fn liberer(&self, reference: &str, quantite: u32) -> Result<(), ErreurInfra> {
        sqlx::query("update produit set stock = stock + $2 where reference = $1")
            .bind(reference)
            .bind(quantite as i32)
            .execute(&self.0)
            .await
            .map_err(infra)?;
        Ok(())
    }
}

pub struct PgCommandes(pub PgPool);

impl Commandes for PgCommandes {
    async fn enregistrer(&self, commande: &Commande) -> Result<u64, ErreurInfra> {
        let mut tx = self.0.begin().await.map_err(infra)?;
        let (id,): (i64,) =
            sqlx::query_as("insert into commande (client) values ($1) returning id")
                .bind(&commande.client)
                .fetch_one(&mut *tx)
                .await
                .map_err(infra)?;
        for l in &commande.lignes {
            sqlx::query("insert into ligne (commande_id, reference, quantite, prix_centimes) values ($1, $2, $3, $4)")
                .bind(id)
                .bind(&l.reference)
                .bind(l.quantite as i32)
                .bind(l.prix_centimes as i64)
                .execute(&mut *tx)
                .await
                .map_err(infra)?;
        }
        tx.commit().await.map_err(infra)?;
        Ok(id as u64)
    }
}
