//! Chapitre III.3 : la date de livraison.

use jiff::civil::{Date, Time, Weekday, date, time};
use jiff::{ToSpan, Zoned};

/// L'heure limite de préparation : après 14 h, la commande part le
/// lendemain ouvré.
pub const HEURE_LIMITE: Time = time(14, 0, 0, 0);

/// Les jours fériés français de 2026 et 2027 qui tombent en semaine.
pub const FERIES: [Date; 15] = [
    date(2026, 1, 1),
    date(2026, 4, 6),
    date(2026, 5, 1),
    date(2026, 5, 8),
    date(2026, 5, 14),
    date(2026, 5, 25),
    date(2026, 7, 14),
    date(2026, 11, 11),
    date(2026, 12, 25),
    date(2027, 1, 1),
    date(2027, 3, 29),
    date(2027, 5, 6),
    date(2027, 5, 17),
    date(2027, 7, 14),
    date(2027, 11, 11),
];

/// Un jour ouvré : ni samedi, ni dimanche, ni férié.
pub fn ouvre(jour: Date) -> bool {
    !matches!(jour.weekday(), Weekday::Saturday | Weekday::Sunday) && !FERIES.contains(&jour)
}

/// Le jour ouvré suivant `jour` (strictement après).
pub fn jour_ouvre_suivant(jour: Date) -> Date {
    let mut j = jour.tomorrow().unwrap();
    while !ouvre(j) {
        j = j.tomorrow().unwrap();
    }
    j
}

/// La date de livraison : expédition le jour même avant 14 h (heure de
/// l'entrepôt) si le jour est ouvré, sinon le jour ouvré suivant ; puis
/// `delai` jours ouvrés de transport.
pub fn livraison(commande: &Zoned, delai: u32) -> Date {
    let locale = commande.in_tz("Europe/Paris").unwrap();
    let jour = locale.date();
    let mut expedition = if ouvre(jour) && locale.time() < HEURE_LIMITE {
        jour
    } else {
        jour_ouvre_suivant(jour)
    };
    for _ in 0..delai {
        expedition = jour_ouvre_suivant(expedition);
    }
    expedition
}

/// « mar. 12/05 » : le jour en français, sans dépendre de la locale.
pub fn jour_fr(jour: Date) -> String {
    let nom = match jour.weekday() {
        Weekday::Monday => "lun.",
        Weekday::Tuesday => "mar.",
        Weekday::Wednesday => "mer.",
        Weekday::Thursday => "jeu.",
        Weekday::Friday => "ven.",
        Weekday::Saturday => "sam.",
        Weekday::Sunday => "dim.",
    };
    format!("{nom} {}", jour.strftime("%d/%m"))
}

/// Ajoute un nombre de jours calendaires, pour comparer.
pub fn plus_jours(jour: Date, n: i64) -> Date {
    jour.checked_add(n.days()).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendredi_soir_livre_mercredi() {
        let commande: Zoned = "2026-05-15T18:30[Europe/Paris]".parse().unwrap();
        // expédition lundi 18, deux jours ouvrés : mercredi 20.
        assert_eq!(livraison(&commande, 2), date(2026, 5, 20));
    }
}
