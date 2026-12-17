//! Le train de six semaines : la date prévue de chaque version, comparée à
//! la date du compilateur installé.
//!
//!     train 1.0.0=2015-05-13 1.13.0=2016-11-07 …

use jiff::ToSpan;
use jiff::civil::{Date, date};

fn main() {
    let premiere = date(2015, 5, 15); // sortie de Rust 1.0
    let mut points: Vec<(u32, Date)> = Vec::new();
    println!("   version    prévue (1.0 + n × 6 semaines)   compilateur   écart");
    for arg in std::env::args().skip(1) {
        let (version, jour) = arg.split_once('=').expect("version=date");
        let mineure: u32 = version.split('.').nth(1).unwrap().parse().unwrap();
        let reelle: Date = jour.parse().unwrap();
        let prevue = premiere.checked_add((mineure as i64 * 42).days()).unwrap();
        let ecart = (reelle - prevue).get_days();
        println!("   {version:<10} {prevue}                      {reelle}    {ecart:+} j");
        points.push((mineure, reelle));
    }
    if let (Some(&(m1, d1)), Some(&(m2, d2))) = (points.first(), points.last())
        && m2 > m1
    {
        let jours = (d2 - d1).get_days() as f64;
        println!(
            "   de 1.{m1} à 1.{m2} : {} versions en {jours} jours, {:.1} jours chacune",
            m2 - m1,
            jours / (m2 - m1) as f64
        );
    }
}
