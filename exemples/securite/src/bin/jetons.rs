//! Valider les jetons d'un fournisseur d'identité OpenID Connect, simulé ici :
//! il signe des JWT avec une clé ECDSA P-256 et publie la clé publique (JWKS).

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{Request, StatusCode, header};
use axum::routing::get;
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jsonwebtoken::jwk::{Jwk, JwkSet};
use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, decode_header, encode,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tower::ServiceExt;

const EMETTEUR: &str = "https://identite.boutique.example";
const AUDIENCE: &str = "api-commandes";

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Revendications {
    iss: String,
    aud: String,
    sub: String,
    exp: u64,
    scope: String,
}

fn maintenant() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

/// Un fournisseur d'identité : une paire de clés et son identifiant (kid).
struct Fournisseur {
    cle: EncodingKey,
    jwk: Jwk,
}

impl Fournisseur {
    fn nouveau(kid: &str) -> Self {
        let paire = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).unwrap();
        let cle = EncodingKey::from_ec_der(&paire.serialize_der());
        let mut jwk = Jwk::from_encoding_key(&cle, Algorithm::ES256).unwrap();
        jwk.common.key_id = Some(kid.to_string());
        Fournisseur { cle, jwk }
    }

    fn signer(&self, r: &Revendications) -> String {
        let mut entete = Header::new(Algorithm::ES256);
        entete.kid = self.jwk.common.key_id.clone();
        encode(&entete, r, &self.cle).unwrap()
    }
}

fn revendications(scope: &str) -> Revendications {
    Revendications {
        iss: EMETTEUR.into(),
        aud: AUDIENCE.into(),
        sub: "alice".into(),
        exp: maintenant() + 300,
        scope: scope.into(),
    }
}

/// Ce que l'API sait faire : retrouver la clé par son kid, puis tout vérifier.
fn valider(jwks: &JwkSet, jeton: &str) -> Result<Revendications, String> {
    let entete = decode_header(jeton).map_err(|e| format!("en-tête illisible : {e}"))?;
    let kid = entete.kid.ok_or("pas de kid")?;
    let jwk = jwks.find(&kid).ok_or(format!("kid inconnu : {kid}"))?;
    let cle = DecodingKey::from_jwk(jwk).map_err(|e| e.to_string())?;
    // Seul ES256 est accepté : l'algorithme ne vient jamais du jeton.
    let mut v = Validation::new(Algorithm::ES256);
    v.set_issuer(&[EMETTEUR]);
    v.set_audience(&[AUDIENCE]);
    v.leeway = 30;
    decode::<Revendications>(jeton, &cle, &v)
        .map(|d| d.claims)
        .map_err(|e| format!("{:?}", e.kind()))
}

fn falsifier(jeton: &str, f: impl Fn(&mut serde_json::Value)) -> String {
    let parties: Vec<&str> = jeton.split('.').collect();
    let mut charge: serde_json::Value =
        serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parties[1]).unwrap()).unwrap();
    f(&mut charge);
    format!(
        "{}.{}.{}",
        parties[0],
        URL_SAFE_NO_PAD.encode(charge.to_string()),
        parties[2]
    )
}

/// L'extracteur : un utilisateur authentifié, ou un refus 401.
struct Utilisateur(Revendications);

impl FromRequestParts<Arc<JwkSet>> for Utilisateur {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        jwks: &Arc<JwkSet>,
    ) -> Result<Self, Self::Rejection> {
        let jeton = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or((StatusCode::UNAUTHORIZED, "jeton absent"))?;
        valider(jwks, jeton)
            .map(Utilisateur)
            .map_err(|_| (StatusCode::UNAUTHORIZED, "jeton invalide"))
    }
}

async fn mes_commandes(Utilisateur(u): Utilisateur) -> Result<String, (StatusCode, &'static str)> {
    if !u.scope.split(' ').any(|s| s == "commandes:lire") {
        return Err((StatusCode::FORBIDDEN, "droit commandes:lire manquant"));
    }
    Ok(format!("commandes de {}", u.sub))
}

#[tokio::main]
async fn main() {
    // Le fournisseur publie sa clé publique sur une adresse connue.
    let idp = Fournisseur::nouveau("cle-2026-12");
    let publiees = JwkSet {
        keys: vec![idp.jwk.clone()],
    };
    let ecouteur = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let adresse = ecouteur.local_addr().unwrap();
    tokio::spawn(
        axum::serve(
            ecouteur,
            Router::new().route(
                "/.well-known/jwks.json",
                get(move || async move { Json(publiees) }),
            ),
        )
        .into_future(),
    );

    // L'API télécharge les clés au démarrage (et les recharge quand un kid est inconnu).
    let jwks: JwkSet = reqwest::get(format!("http://{adresse}/.well-known/jwks.json"))
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let k = &jwks.keys[0];
    println!(
        "-- JWKS du fournisseur : {} clé, kid {:?}, algorithme {:?}",
        jwks.keys.len(),
        k.common.key_id.as_deref().unwrap(),
        k.common.key_algorithm.unwrap()
    );

    let bon = idp.signer(&revendications("commandes:lire"));
    let parties: Vec<&str> = bon.split('.').collect();
    println!(
        "-- un jeton : {} octets, en trois parties de {}, {} et {} caractères",
        bon.len(),
        parties[0].len(),
        parties[1].len(),
        parties[2].len()
    );
    println!(
        "   en-tête décodé : {}",
        String::from_utf8(URL_SAFE_NO_PAD.decode(parties[0]).unwrap()).unwrap()
    );

    let pirate = Fournisseur::nouveau("cle-2026-12");
    let inconnu = Fournisseur::nouveau("cle-pirate");
    let hs256 = encode(
        &{
            let mut h = Header::new(Algorithm::HS256);
            h.kid = Some("cle-2026-12".into());
            h
        },
        &revendications("admin"),
        &EncodingKey::from_secret(serde_json::to_string(&idp.jwk).unwrap().as_bytes()).unwrap(),
    )
    .unwrap();
    let aucun = format!(
        "{}.{}.",
        URL_SAFE_NO_PAD.encode(r#"{"alg":"none","typ":"JWT","kid":"cle-2026-12"}"#),
        parties[1]
    );
    let cas: Vec<(&str, String)> = vec![
        ("jeton valide", bon.clone()),
        (
            "expiré depuis une heure",
            idp.signer(&Revendications {
                exp: maintenant() - 3600,
                ..revendications("commandes:lire")
            }),
        ),
        (
            "pour une autre API (aud)",
            idp.signer(&Revendications {
                aud: "api-paiement".into(),
                ..revendications("commandes:lire")
            }),
        ),
        (
            "d'un autre émetteur (iss)",
            idp.signer(&Revendications {
                iss: "https://ailleurs.example".into(),
                ..revendications("commandes:lire")
            }),
        ),
        (
            "charge modifiée : scope admin",
            falsifier(&bon, |c| c["scope"] = "admin".into()),
        ),
        (
            "signé par une autre clé, même kid",
            pirate.signer(&revendications("admin")),
        ),
        ("kid inconnu", inconnu.signer(&revendications("admin"))),
        ("alg: none, sans signature", aucun),
        ("HS256 avec la clé publique", hs256),
    ];
    println!("-- validation : signature, algorithme, iss, aud, exp");
    for (nom, jeton) in &cas {
        match valider(&jwks, jeton) {
            Ok(r) => println!("   {nom:<36} accepté : sub {}, scope {}", r.sub, r.scope),
            Err(e) => println!("   {nom:<36} refusé : {e}"),
        }
    }

    println!("-- l'API protégée : 401 sans identité valide, 403 sans le droit");
    let app = Router::new()
        .route("/mes-commandes", get(mes_commandes))
        .with_state(Arc::new(jwks));
    let sans_droit = idp.signer(&revendications("profil:lire"));
    for (nom, jeton) in [
        ("sans jeton", None),
        ("jeton falsifié", Some(cas[4].1.clone())),
        ("jeton sans le droit", Some(sans_droit)),
        ("jeton valide", Some(bon)),
    ] {
        let mut req = Request::get("/mes-commandes");
        if let Some(j) = jeton {
            req = req.header(header::AUTHORIZATION, format!("Bearer {j}"));
        }
        let r = app
            .clone()
            .oneshot(req.body(axum::body::Body::empty()).unwrap())
            .await
            .unwrap();
        let statut = r.status();
        let corps = axum::body::to_bytes(r.into_body(), 1024).await.unwrap();
        println!("   {nom:<20} {statut} {}", String::from_utf8_lossy(&corps));
    }
}
