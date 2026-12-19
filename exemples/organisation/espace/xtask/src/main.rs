//! `cargo xtask architecture` : vérifie les règles de l'espace de travail à
//! partir de `cargo metadata`, sans script shell ni outil à installer.

use std::process::{Command, ExitCode};

/// Ce que le domaine n'a pas le droit d'utiliser, même indirectement.
const INTERDITS_AU_DOMAINE: [&str; 4] = ["axum", "tokio", "hyper", "sqlx"];

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("architecture") => architecture(),
        _ => {
            eprintln!("usage : cargo xtask architecture");
            ExitCode::FAILURE
        }
    }
}

fn architecture() -> ExitCode {
    let sortie = match Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1"])
        .output()
    {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cargo metadata : {e}");
            return ExitCode::FAILURE;
        }
    };
    let meta: serde_json::Value = match serde_json::from_slice(&sortie.stdout) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("cargo metadata illisible : {e}");
            return ExitCode::FAILURE;
        }
    };
    let paquets = meta["packages"].as_array().cloned().unwrap_or_default();
    let nom_de = |id: &str| {
        paquets
            .iter()
            .find(|p| p["id"] == id)
            .and_then(|p| p["name"].as_str())
            .unwrap_or("?")
            .to_string()
    };
    let noeuds = meta["resolve"]["nodes"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let mut fautes = Vec::new();

    // Toutes les dépendances du domaine, directes et indirectes.
    let domaine = paquets
        .iter()
        .find(|p| p["name"] == "boutique-domaine")
        .and_then(|p| p["id"].as_str());
    if let Some(id) = domaine {
        let mut a_voir = vec![id.to_string()];
        let mut vus = std::collections::BTreeSet::new();
        while let Some(id) = a_voir.pop() {
            if !vus.insert(id.clone()) {
                continue;
            }
            if let Some(n) = noeuds.iter().find(|n| n["id"] == id.as_str()) {
                for d in n["deps"].as_array().into_iter().flatten() {
                    let normale = d["dep_kinds"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|k| k["kind"].is_null());
                    if normale && let Some(dep) = d["pkg"].as_str() {
                        a_voir.push(dep.to_string());
                    }
                }
            }
        }
        let noms: std::collections::BTreeSet<String> = vus.iter().map(|id| nom_de(id)).collect();
        println!(
            "   boutique-domaine dépend de {} paquets : {:?}",
            noms.len() - 1,
            noms.iter()
                .filter(|n| *n != "boutique-domaine")
                .collect::<Vec<_>>()
        );
        for interdit in INTERDITS_AU_DOMAINE {
            if noms.contains(interdit) {
                fautes.push(format!("boutique-domaine dépend de {interdit}"));
            }
        }
    }

    // Chaque paquet de l'espace hérite des règles communes.
    for membre in meta["workspace_members"].as_array().into_iter().flatten() {
        let Some(p) = paquets.iter().find(|p| p["id"] == *membre) else {
            continue;
        };
        let nom = p["name"].as_str().unwrap_or("?");
        if p["license"].is_null() || p["rust_version"].is_null() {
            fautes.push(format!("{nom} : licence ou rust-version manquante"));
        }
    }

    if fautes.is_empty() {
        println!("   architecture respectée");
        ExitCode::SUCCESS
    } else {
        for f in &fautes {
            println!("   règle enfreinte : {f}");
        }
        ExitCode::FAILURE
    }
}
