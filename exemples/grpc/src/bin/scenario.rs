//! Le serveur gRPC et un client, reliés par une vraie connexion HTTP/2 locale.

use grpc::ServiceStock;
use grpc::stock::stock_client::StockClient;
use grpc::stock::stock_server::StockServer;
use grpc::stock::{ConsulterRequete, Reservation, SuivreRequete};
use std::time::{Duration, Instant};
use tokio_stream::wrappers::TcpListenerStream;
use tonic::Request;
use tonic::transport::Server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ecouteur = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let adresse = format!("http://{}", ecouteur.local_addr()?);
    let service = ServiceStock::new(&[
        ("CAF-0042", 1, 3490),
        ("FIL-0007", 500, 200),
        ("LENT-0001", 3, 990),
    ]);
    tokio::spawn(
        Server::builder()
            .add_service(StockServer::new(service))
            .serve_with_incoming(TcpListenerStream::new(ecouteur)),
    );
    let mut client = StockClient::connect(adresse).await?;

    println!("-- appels unaires : Consulter");
    for reference in ["CAF-0042", "THE-0001", ""] {
        let reponse = client
            .consulter(ConsulterRequete {
                reference: reference.into(),
            })
            .await;
        match reponse {
            Ok(r) => println!("   {reference:<9} → {:?}", r.into_inner()),
            Err(s) => println!("   {reference:<9} → {:?} : {}", s.code(), s.message()),
        }
    }
    let mut requete = Request::new(ConsulterRequete {
        reference: "LENT-0001".into(),
    });
    requete.set_timeout(Duration::from_millis(100));
    let debut = Instant::now();
    let reponse = client.consulter(requete).await;
    let duree = debut.elapsed().as_millis() / 10 * 10;
    match reponse {
        Ok(r) => println!("   LENT-0001, délai 100 ms → {:?}", r.into_inner()),
        Err(s) => println!(
            "   LENT-0001, délai 100 ms → {:?} : {} (après ~{duree} ms)",
            s.code(),
            s.message()
        ),
    }

    println!("-- flux serveur (Suivre) et flux client (Reserver), en même temps");
    let mut suivi = client
        .clone()
        .suivre(SuivreRequete {
            references: vec!["CAF-0042".into(), "FIL-0007".into()],
        })
        .await?
        .into_inner();
    let recus = tokio::spawn(async move {
        let mut recus = Vec::new();
        while recus.len() < 5 {
            match tokio::time::timeout(Duration::from_secs(2), suivi.message()).await {
                Ok(Ok(Some(n))) => recus.push(n),
                _ => break,
            }
        }
        recus
    });
    tokio::time::sleep(Duration::from_millis(50)).await;
    let reservations = [
        ("CAF-0042", 1),
        ("CAF-0042", 1),
        ("FIL-0007", 10),
        ("FIL-0007", 600),
        ("FIL-0007", 5),
    ];
    let flux = tokio_stream::iter(reservations.map(|(r, q)| Reservation {
        reference: r.into(),
        quantite: q,
    }));
    let bilan = client.reserver(flux).await?.into_inner();
    println!("   Reserver, 5 réservations envoyées en flux → {bilan:?}");
    for n in recus.await? {
        println!("   Suivre ← {} : {} disponibles", n.reference, n.disponible);
    }
    Ok(())
}
