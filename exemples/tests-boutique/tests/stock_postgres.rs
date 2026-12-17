//! Le dernier moulin, sur un vrai PostgreSQL lancé par testcontainers.

use std::sync::Arc;
use std::time::Instant;
use testcontainers_modules::postgres::Postgres;
use testcontainers_modules::testcontainers::runners::AsyncRunner;
use testcontainers_modules::testcontainers::{ContainerAsync, ImageExt};
use tokio_postgres::{Client, NoTls};

async fn base() -> (ContainerAsync<Postgres>, u16) {
    let debut = Instant::now();
    let conteneur = Postgres::default()
        .with_name("docker.io/library/postgres")
        .with_tag("18-alpine")
        .start()
        .await
        .unwrap();
    let port = conteneur.get_host_port_ipv4(5432).await.unwrap();
    println!(
        "   PostgreSQL 18 prêt en {:.1} s",
        debut.elapsed().as_secs_f64()
    );
    (conteneur, port)
}

async fn connexion(port: u16) -> Client {
    let url = format!("host=127.0.0.1 port={port} user=postgres password=postgres dbname=postgres");
    let (client, conn) = tokio_postgres::connect(&url, NoTls).await.unwrap();
    tokio::spawn(conn);
    client
}

async fn stock(c: &Client) -> i32 {
    c.query_one("select stock from produit where id = 1", &[])
        .await
        .unwrap()
        .get(0)
}

#[tokio::test]
#[ignore = "nécessite Docker ou Podman"]
async fn lire_puis_ecrire_survend() {
    let (_conteneur, port) = base().await;
    let (a, b) = (connexion(port).await, connexion(port).await);
    a.batch_execute("create table produit (id int primary key, stock int not null); insert into produit values (1, 1)")
        .await
        .unwrap();
    // Deux commandes lisent le stock, puis écrivent chacune stock - 1.
    let lu_a = stock(&a).await;
    let lu_b = stock(&b).await;
    let mut acceptees = 0;
    for (c, lu) in [(&a, lu_a), (&b, lu_b)] {
        if lu >= 1 {
            c.execute("update produit set stock = $1 where id = 1", &[&(lu - 1)])
                .await
                .unwrap();
            acceptees += 1;
        }
    }
    println!(
        "   lire puis écrire : {acceptees} commandes acceptées, stock final {}",
        stock(&a).await
    );
    assert_eq!(acceptees, 2, "le défaut que ce test documente");
}

#[tokio::test]
#[ignore = "nécessite Docker ou Podman"]
async fn update_conditionnel_vend_une_fois() {
    let (_conteneur, port) = base().await;
    let admin = connexion(port).await;
    admin
        .batch_execute("create table produit (id int primary key, stock int not null); insert into produit values (1, 1)")
        .await
        .unwrap();
    let mut clients = Vec::new();
    for _ in 0..20 {
        clients.push(Arc::new(connexion(port).await));
    }
    let taches: Vec<_> = clients
        .into_iter()
        .map(|c| {
            tokio::spawn(async move {
                c.execute(
                    "update produit set stock = stock - 1 where id = 1 and stock >= 1",
                    &[],
                )
                .await
                .unwrap()
            })
        })
        .collect();
    let mut acceptees = 0;
    for t in taches {
        acceptees += t.await.unwrap();
    }
    println!(
        "   update conditionnel, 20 commandes simultanées : {acceptees} acceptée, stock final {}",
        stock(&admin).await
    );
    assert_eq!(acceptees, 1);
    assert_eq!(stock(&admin).await, 0);
}
