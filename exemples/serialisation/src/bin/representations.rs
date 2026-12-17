//! Les quatre façons d'écrire une énumération en JSON.

use serde::Serialize;

#[derive(Serialize)]
enum Externe {
    Carte { derniers_chiffres: &'static str },
    Especes,
}

#[derive(Serialize)]
#[serde(tag = "type")]
enum Interne {
    Carte { derniers_chiffres: &'static str },
    Especes,
}

#[derive(Serialize)]
#[serde(tag = "type", content = "details")]
enum Adjacente {
    Carte { derniers_chiffres: &'static str },
    Especes,
}

#[derive(Serialize)]
#[serde(untagged)]
enum SansEtiquette {
    Carte { derniers_chiffres: &'static str },
    Especes,
}

fn main() {
    println!("-- par défaut (étiquette externe)");
    println!(
        "   {}",
        serde_json::to_string(&Externe::Carte {
            derniers_chiffres: "9012"
        })
        .unwrap()
    );
    println!("   {}", serde_json::to_string(&Externe::Especes).unwrap());
    println!("-- #[serde(tag = \"type\")] (étiquette interne)");
    println!(
        "   {}",
        serde_json::to_string(&Interne::Carte {
            derniers_chiffres: "9012"
        })
        .unwrap()
    );
    println!("   {}", serde_json::to_string(&Interne::Especes).unwrap());
    println!("-- #[serde(tag = \"type\", content = \"details\")] (étiquette adjacente)");
    println!(
        "   {}",
        serde_json::to_string(&Adjacente::Carte {
            derniers_chiffres: "9012"
        })
        .unwrap()
    );
    println!("   {}", serde_json::to_string(&Adjacente::Especes).unwrap());
    println!("-- #[serde(untagged)] (sans étiquette)");
    println!(
        "   {}",
        serde_json::to_string(&SansEtiquette::Carte {
            derniers_chiffres: "9012"
        })
        .unwrap()
    );
    println!(
        "   {}",
        serde_json::to_string(&SansEtiquette::Especes).unwrap()
    );
}
