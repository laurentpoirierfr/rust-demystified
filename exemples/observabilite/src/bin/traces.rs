//! Lit les traces d'un service dans Jaeger (API v3, au format OTLP JSON) et
//! les affiche en arbre.
//!   JAEGER=http://127.0.0.1:16686 traces vitrine

use serde_json::Value;
use std::collections::HashMap;

struct Span {
    service: String,
    id: String,
    parent: String,
    nom: String,
    debut: u64,
    duree_ms: f64,
    erreur: bool,
    evenements: Vec<String>,
}

fn texte(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn nombre(v: &Value) -> u64 {
    v.as_str().and_then(|s| s.parse().ok()).unwrap_or(0)
}

fn afficher(spans: &[Span], parent: &str, profondeur: usize) {
    let mut enfants: Vec<&Span> = spans.iter().filter(|s| s.parent == parent).collect();
    enfants.sort_by_key(|s| s.debut);
    for s in enfants {
        let nom = format!("{}{}", "  ".repeat(profondeur), s.nom);
        println!(
            "   {:<8} {:<34} {:>6.0} ms{}",
            s.service,
            nom,
            s.duree_ms,
            if s.erreur { "  ERREUR" } else { "" }
        );
        for e in &s.evenements {
            println!("   {:<8} {}  · {e}", "", "  ".repeat(profondeur));
        }
        afficher(spans, &s.id, profondeur + 1);
    }
}

#[tokio::main]
async fn main() {
    let service = std::env::args().nth(1).expect("usage : traces <service>");
    let jaeger = std::env::var("JAEGER").unwrap_or_else(|_| "http://127.0.0.1:16686".into());
    let url = format!(
        "{jaeger}/api/v3/traces?query.service_name={service}&query.start_time_min=2026-01-01T00:00:00Z&query.start_time_max=2100-01-01T00:00:00Z"
    );
    let reponse: Value = reqwest::get(url).await.unwrap().json().await.unwrap();
    let mut par_trace: HashMap<String, Vec<Span>> = HashMap::new();
    for rs in reponse["result"]["resourceSpans"]
        .as_array()
        .into_iter()
        .flatten()
    {
        let service = rs["resource"]["attributes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["key"] == "service.name")
            .map(|a| texte(&a["value"]["stringValue"]))
            .unwrap_or_default();
        for ss in rs["scopeSpans"].as_array().into_iter().flatten() {
            for s in ss["spans"].as_array().into_iter().flatten() {
                let debut = nombre(&s["startTimeUnixNano"]);
                let fin = nombre(&s["endTimeUnixNano"]);
                let evenements = s["events"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|e| {
                        let niveau = e["attributes"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .find(|a| a["key"] == "level")
                            .map(|a| texte(&a["value"]["stringValue"]))
                            .unwrap_or_default();
                        format!("{niveau} {}", texte(&e["name"]))
                    })
                    .collect();
                par_trace
                    .entry(texte(&s["traceId"]))
                    .or_default()
                    .push(Span {
                        service: service.clone(),
                        id: texte(&s["spanId"]),
                        parent: texte(&s["parentSpanId"]),
                        nom: texte(&s["name"]),
                        debut,
                        duree_ms: (fin - debut) as f64 / 1e6,
                        erreur: s["status"]["code"] == 2,
                        evenements,
                    });
            }
        }
    }
    let mut traces: Vec<(String, Vec<Span>)> = par_trace.into_iter().collect();
    traces.sort_by_key(|(_, spans)| spans.iter().map(|s| s.debut).min());
    println!(
        "-- Jaeger : {} trace(s) pour le service {service}",
        traces.len()
    );
    for (id, spans) in &traces {
        let mut services: Vec<&str> = spans.iter().map(|s| s.service.as_str()).collect();
        services.sort();
        services.dedup();
        println!(
            "   trace {}… : {} spans, services {}",
            &id[..8],
            spans.len(),
            services.join(" et ")
        );
        let racines: Vec<String> = spans
            .iter()
            .filter(|s| !spans.iter().any(|p| p.id == s.parent))
            .map(|s| s.parent.clone())
            .collect();
        for r in racines.iter().take(1) {
            afficher(spans, r, 0);
        }
    }
}
