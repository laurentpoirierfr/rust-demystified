//! La date de livraison promise au client.

use jiff::Zoned;
use jiff::civil::date;
use temps::{jour_fr, livraison, plus_jours};

fn main() {
    let commandes = [
        ("mardi matin", "2026-05-12T09:15[Europe/Paris]"),
        ("mardi 14 h 05", "2026-05-12T14:05[Europe/Paris]"),
        ("vendredi soir", "2026-05-15T18:30[Europe/Paris]"),
        ("veille de l'Ascension", "2026-05-13T16:00[Europe/Paris]"),
        ("samedi", "2026-05-16T10:00[Europe/Paris]"),
        ("Montréal, mardi 9 h", "2026-05-12T09:00[America/Montreal]"),
        ("Tokyo, mardi 18 h", "2026-05-12T18:00[Asia/Tokyo]"),
    ];
    println!("-- livraison en 2 jours ouvrés, départ avant 14 h (heure de Paris)");
    for (nom, texte) in commandes {
        let commande: Zoned = texte.parse().unwrap();
        let paris = commande.in_tz("Europe/Paris").unwrap();
        let jour = livraison(&commande, 2);
        println!(
            "   {nom:<22} {} {} (Paris) → {} : J+{}",
            jour_fr(paris.date()),
            paris.strftime("%H:%M"),
            jour_fr(jour),
            (jour - paris.date()).get_days()
        );
    }
    let debut = date(2026, 5, 1);
    let fin = date(2026, 5, 31);
    let ouvres = (0..31)
        .map(|i| plus_jours(debut, i))
        .filter(|j| temps::ouvre(*j))
        .count();
    println!(
        "-- jours ouvrés en mai 2026 : {ouvres} sur {}",
        (fin - debut).get_days() + 1
    );
}
