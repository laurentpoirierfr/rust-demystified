//! Fuseaux horaires et heure d'été.

use jiff::civil::date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan, Zoned};

fn main() {
    // Un instant, trois horloges.
    let instant: Timestamp = "2026-05-12T07:15:00Z".parse().unwrap();
    println!("-- un même instant : {instant}");
    for zone in ["Europe/Paris", "America/Montreal", "Asia/Tokyo"] {
        let z = instant.in_tz(zone).unwrap();
        println!("   {zone:<17} {}", z.strftime("%Y-%m-%d %H:%M %Z (UTC%:z)"));
    }

    let paris = TimeZone::get("Europe/Paris").unwrap();
    println!("-- passage à l'heure d'été : dimanche 29 mars 2026, 2 h → 3 h");
    let trou = date(2026, 3, 29).at(2, 30, 0, 0);
    println!("   2 h 30 : {:?}", paris.to_ambiguous_zoned(trou).offset());
    let z = trou.to_zoned(paris.clone()).unwrap();
    println!("   to_zoned(2 h 30) = {z}");
    println!(
        "   en mode strict : {:?}",
        paris
            .to_ambiguous_zoned(trou)
            .unambiguous()
            .map(|z| z.to_string())
            .map_err(|e| e.to_string())
    );

    println!("-- retour à l'heure d'hiver : dimanche 25 octobre 2026, 3 h → 2 h");
    let double = date(2026, 10, 25).at(2, 30, 0, 0);
    let ambigu = paris.to_ambiguous_zoned(double);
    println!("   2 h 30 : {:?}", ambigu.offset());
    println!("   première : {}", ambigu.clone().earlier().unwrap());
    println!("   seconde  : {}", ambigu.later().unwrap());

    println!("-- une commande la veille du changement d'heure, samedi 28 mars 2026 à 10 h");
    let commande: Zoned = "2026-03-28T10:00[Europe/Paris]".parse().unwrap();
    println!("   + 1 jour   = {}", commande.checked_add(1.day()).unwrap());
    println!(
        "   + 24 h     = {}",
        commande.checked_add(24.hours()).unwrap()
    );
    println!(
        "   durée réelle du dimanche 29 mars : {:?}",
        date(2026, 3, 29)
            .to_zoned(paris.clone())
            .unwrap()
            .duration_until(&date(2026, 3, 30).to_zoned(paris.clone()).unwrap())
    );
}
