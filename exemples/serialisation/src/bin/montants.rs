//! Des montants exacts en JSON : f64, centimes en chaîne, ou Decimal.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serialisation::Centimes;

#[derive(Debug, Deserialize, Serialize)]
struct PrixFlottant {
    prix: f64,
}

#[derive(Debug, Deserialize, Serialize)]
struct PrixDecimal {
    prix: Decimal,
}

#[derive(Debug, Deserialize, Serialize)]
struct PrixCentimes {
    prix: Centimes,
}

fn main() {
    println!("-- 0.10 + 0.20 en f64 = {}", 0.10_f64 + 0.20);
    // Dix filtres à 0,10 €, lus dans dix lignes JSON.
    let lignes = [r#"{"prix":0.10}"#; 10];
    let total: f64 = lignes
        .iter()
        .map(|l| serde_json::from_str::<PrixFlottant>(l).unwrap().prix)
        .sum();
    println!(
        "-- f64 : dix lignes à 0.10 = {total} ; égal à 1.0 ? {}",
        total == 1.0
    );
    println!(
        "   réécrit : {}",
        serde_json::to_string(&PrixFlottant { prix: total }).unwrap()
    );

    let lignes = [r#"{"prix":"0.10"}"#; 10];
    let total: Decimal = lignes
        .iter()
        .map(|l| serde_json::from_str::<PrixDecimal>(l).unwrap().prix)
        .sum();
    println!(
        "-- Decimal : dix lignes à \"0.10\" = {total} ; égal à 1 ? {}",
        total == Decimal::ONE
    );
    println!(
        "   réécrit : {}",
        serde_json::to_string(&PrixDecimal { prix: total }).unwrap()
    );
    let total: u64 = lignes
        .iter()
        .map(|l| serde_json::from_str::<PrixCentimes>(l).unwrap().prix.0)
        .sum();
    println!("-- Centimes : dix lignes à \"0.10\" = {}", Centimes(total));
    println!(
        "   réécrit : {}",
        serde_json::to_string(&PrixCentimes {
            prix: Centimes(total)
        })
        .unwrap()
    );
    for texte in [r#"{"prix":"19.9"}"#, r#"{"prix":19.9}"#] {
        println!(
            "   {texte} : {:?}",
            serde_json::from_str::<PrixCentimes>(texte).map_err(|e| e.to_string())
        );
    }

    // Un grand entier : JavaScript lit les nombres JSON en f64.
    let identifiant: u64 = 9_007_199_254_740_993;
    println!(
        "-- identifiant {identifiant} lu comme un f64 : {}",
        identifiant as f64 as u64
    );
}
