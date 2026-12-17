//! Le catalogue en HTTP : quelques requêtes, leurs statuts et leurs corps.

use http_boutique::{Catalogue, catalogue, demarrer};
use reqwest::Method;

#[tokio::main]
async fn main() {
    let adresse = demarrer(catalogue(Catalogue::exemple())).await;
    let client = reqwest::Client::new();
    let requetes: [(Method, &str, Option<&str>); 8] = [
        (Method::GET, "/produits/1", None),
        (Method::GET, "/produits/42", None),
        (Method::GET, "/produits/abc", None),
        (
            Method::POST,
            "/commandes",
            Some(r#"{"produit":1,"quantite":1}"#),
        ),
        (
            Method::POST,
            "/commandes",
            Some(r#"{"produit":1,"quantite":1}"#),
        ),
        (Method::POST, "/commandes", Some(r#"{"produit":2}"#)),
        (
            Method::POST,
            "/commandes",
            Some(r#"{"produit":2,"quantite":-3}"#),
        ),
        (Method::DELETE, "/produits/1", None),
    ];
    for (methode, chemin, corps) in requetes {
        let mut requete = client.request(methode.clone(), format!("http://{adresse}{chemin}"));
        if let Some(corps) = corps {
            requete = requete
                .header("content-type", "application/json")
                .body(corps);
        }
        let reponse = requete.send().await.unwrap();
        let statut = reponse.status();
        let lieu = reponse
            .headers()
            .get("location")
            .map(|v| format!(" · Location: {}", v.to_str().unwrap()))
            .unwrap_or_default();
        let texte = reponse.text().await.unwrap();
        println!("-- {methode} {chemin} {}", corps.unwrap_or(""));
        println!("   {statut}{lieu}");
        if !texte.is_empty() {
            println!("   {texte}");
        }
    }
}
