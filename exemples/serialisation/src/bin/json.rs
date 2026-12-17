//! La commande en JSON, aller et retour, et les erreurs de lecture.

use serialisation::{Commande, exemple};

fn main() {
    let commande = exemple();
    let json = serde_json::to_string_pretty(&commande).unwrap();
    println!("-- serde_json::to_string_pretty\n{json}");
    let relue: Commande = serde_json::from_str(&json).unwrap();
    println!(
        "-- relue == commande : {} ; total {} €",
        relue == commande,
        relue.total()
    );

    let compacte = serde_json::to_string(&commande).unwrap();
    println!("-- to_string : {} octets", compacte.len());

    println!("-- JSON envoyés par d'autres services");
    let cas = [
        (
            "champ facultatif absent",
            r#"{"id":7,"client":"Bruno","lignes":[],"paiement":{"type":"virement","iban":"FR76"}}"#,
        ),
        (
            "champ inconnu",
            r#"{"id":7,"client":"Bruno","lignes":[],"paiement":{"type":"virement","iban":"FR76"},"remise":10}"#,
        ),
        (
            "champ manquant",
            r#"{"id":7,"lignes":[],"paiement":{"type":"virement","iban":"FR76"}}"#,
        ),
        (
            "mauvais type",
            r#"{"id":"7","client":"Bruno","lignes":[],"paiement":{"type":"virement","iban":"FR76"}}"#,
        ),
        (
            "montant en nombre",
            r#"{"id":7,"client":"Bruno","lignes":[{"reference":"REF-1","quantite":1,"prixUnitaire":34.9}],"paiement":{"type":"virement","iban":"FR76"}}"#,
        ),
        (
            "paiement inconnu",
            r#"{"id":7,"client":"Bruno","lignes":[],"paiement":{"type":"cheque"}}"#,
        ),
    ];
    for (nom, texte) in cas {
        match serde_json::from_str::<Commande>(texte) {
            Ok(c) => println!(
                "   {nom:<24} Ok : code_promo {:?}, cadeau {}",
                c.code_promo, c.cadeau
            ),
            Err(e) => println!("   {nom:<24} Err : {e}"),
        }
    }
}
