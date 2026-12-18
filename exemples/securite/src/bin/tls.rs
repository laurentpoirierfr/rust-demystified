//! TLS avec rustls : une autorité de certification de la boutique, un serveur
//! et des clients qui acceptent ou refusent la connexion.

use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair, date_time_ymd};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
use rustls::{ClientConfig, RootCertStore, ServerConfig};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_rustls::{TlsAcceptor, TlsConnector};

struct Autorite {
    der: CertificateDer<'static>,
    issuer: Issuer<'static, KeyPair>,
}

fn autorite() -> Autorite {
    let mut p = CertificateParams::new(Vec::<String>::new()).unwrap();
    p.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    p.distinguished_name
        .push(rcgen::DnType::CommonName, "Autorité interne de la boutique");
    let cle = KeyPair::generate().unwrap();
    let cert = p.self_signed(&cle).unwrap();
    Autorite {
        der: cert.der().clone(),
        issuer: Issuer::new(p, cle),
    }
}

/// Un certificat de serveur pour `nom`, signé par l'autorité.
fn certificat(
    ca: &Autorite,
    nom: &str,
    expire: bool,
) -> (CertificateDer<'static>, PrivateKeyDer<'static>) {
    let mut p = CertificateParams::new(vec![nom.to_string()]).unwrap();
    if expire {
        p.not_before = date_time_ymd(2024, 1, 1);
        p.not_after = date_time_ymd(2025, 1, 1);
    }
    let cle = KeyPair::generate().unwrap();
    let cert = p.signed_by(&cle, &ca.issuer).unwrap();
    (
        cert.der().clone(),
        PrivatePkcs8KeyDer::from(cle.serialize_der()).into(),
    )
}

/// Un serveur qui répond « bonjour » à chaque connexion, et rend son adresse.
async fn serveur(
    cert: (CertificateDer<'static>, PrivateKeyDer<'static>),
    versions: &[&'static rustls::SupportedProtocolVersion],
) -> std::net::SocketAddr {
    let config = ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_protocol_versions(versions)
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(vec![cert.0], cert.1)
    .unwrap();
    let accepteur = TlsAcceptor::from(Arc::new(config));
    let ecouteur = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let adresse = ecouteur.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let (tcp, _) = ecouteur.accept().await.unwrap();
            let accepteur = accepteur.clone();
            tokio::spawn(async move {
                if let Ok(mut tls) = accepteur.accept(tcp).await {
                    let _ = tls.write_all(b"bonjour").await;
                    let _ = tls.shutdown().await;
                }
            });
        }
    });
    adresse
}

async fn client(
    nom: &str,
    adresse: std::net::SocketAddr,
    racines: &[CertificateDer<'static>],
    versions: &[&'static rustls::SupportedProtocolVersion],
    nom_demande: &str,
) {
    let mut magasin = RootCertStore::empty();
    for r in racines {
        magasin.add(r.clone()).unwrap();
    }
    let config = ClientConfig::builder_with_provider(Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_protocol_versions(versions)
    .unwrap()
    .with_root_certificates(magasin)
    .with_no_client_auth();
    let tcp = tokio::net::TcpStream::connect(adresse).await.unwrap();
    let nom_serveur = ServerName::try_from(nom_demande.to_string()).unwrap();
    match TlsConnector::from(Arc::new(config))
        .connect(nom_serveur, tcp)
        .await
    {
        Ok(mut tls) => {
            let (_, session) = tls.get_ref();
            let version = session.protocol_version().unwrap();
            let suite = session.negotiated_cipher_suite().unwrap().suite();
            let groupe = session.negotiated_key_exchange_group().map(|g| g.name());
            let mut recu = String::new();
            tls.read_to_string(&mut recu).await.unwrap();
            println!(
                "   {nom:<34} connecté : {version:?}, {suite:?}, échange de clés {groupe:?}, reçu {recu:?}"
            );
        }
        Err(e) => println!("   {nom:<34} refusé : {e}"),
    }
}

#[tokio::main]
async fn main() {
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .unwrap();
    let ca = autorite();
    let pirate = autorite();
    let tls13 = &[&rustls::version::TLS13][..];
    let tls12 = &[&rustls::version::TLS12][..];
    let toutes = rustls::DEFAULT_VERSIONS;

    let normal = serveur(certificat(&ca, "paiement.boutique.local", false), toutes).await;
    let expire = serveur(certificat(&ca, "paiement.boutique.local", true), toutes).await;
    let usurpe = serveur(
        certificat(&pirate, "paiement.boutique.local", false),
        toutes,
    )
    .await;
    let moderne = serveur(certificat(&ca, "paiement.boutique.local", false), tls13).await;

    println!(
        "-- client vers paiement.boutique.local, qui fait confiance à l'autorité de la boutique"
    );
    let nom = "paiement.boutique.local";
    client(
        "certificat valide",
        normal,
        std::slice::from_ref(&ca.der),
        toutes,
        nom,
    )
    .await;
    client(
        "client limité à TLS 1.2",
        normal,
        std::slice::from_ref(&ca.der),
        tls12,
        nom,
    )
    .await;
    client(
        "serveur TLS 1.3 seul, client 1.2",
        moderne,
        std::slice::from_ref(&ca.der),
        tls12,
        nom,
    )
    .await;
    client(
        "certificat expiré",
        expire,
        std::slice::from_ref(&ca.der),
        toutes,
        nom,
    )
    .await;
    client(
        "autre nom demandé",
        normal,
        std::slice::from_ref(&ca.der),
        toutes,
        "stock.boutique.local",
    )
    .await;
    client(
        "signé par une autre autorité",
        usurpe,
        std::slice::from_ref(&ca.der),
        toutes,
        nom,
    )
    .await;
    client("aucune autorité de confiance", normal, &[], toutes, nom).await;
    println!(
        "-- versions que rustls sait parler : {:?}",
        toutes.iter().map(|v| v.version).collect::<Vec<_>>()
    );
}
