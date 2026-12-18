//! Le contrat OpenAPI tiré du code : un résumé, ou le JSON complet avec --json.

use api_boutique::{Catalogue, app};

fn main() {
    let (_, contrat) = app(Catalogue::default());
    if std::env::args().any(|a| a == "--json") {
        println!("{}", contrat.to_pretty_json().unwrap());
        return;
    }
    let version = serde_json::to_value(&contrat.openapi).unwrap();
    println!(
        "-- {} {} (OpenAPI {})",
        contrat.info.title,
        contrat.info.version,
        version.as_str().unwrap_or("?")
    );
    for (chemin, item) in &contrat.paths.paths {
        let operations = [
            ("GET", &item.get),
            ("POST", &item.post),
            ("PUT", &item.put),
            ("DELETE", &item.delete),
        ];
        for (methode, op) in operations {
            if let Some(op) = op {
                let codes: Vec<&str> = op.responses.responses.keys().map(String::as_str).collect();
                println!(
                    "   {:<6} {:<22} {:<8} réponses {}",
                    methode,
                    chemin,
                    op.operation_id.as_deref().unwrap_or("?"),
                    codes.join(" ")
                );
            }
        }
    }
    let schemas = contrat
        .components
        .as_ref()
        .map(|c| c.schemas.keys().cloned().collect::<Vec<_>>());
    println!("   schémas : {}", schemas.unwrap_or_default().join(", "));
    let taille = contrat.to_pretty_json().unwrap().len();
    println!("   {} octets de JSON", taille);
}
