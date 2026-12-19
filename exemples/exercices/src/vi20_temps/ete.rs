//! VI.20.3 : le rappel de 2 h 30 et la nuit du passage à l'heure d'été.

use jiff::civil::{Date, time};
use jiff::{ToSpan, Zoned};

const PARIS: &str = "Europe/Paris";

/// L'heure d'envoi du rappel quotidien de 2 h 30, à Paris, le jour donné.
/// Une heure qui n'existe pas est décalée d'autant (stratégie « compatible »).
pub fn rappel(jour: Date) -> Zoned {
    jour.to_datetime(time(2, 30, 0, 0))
        .in_tz(PARIS)
        .expect("fuseau connu")
}

/// La durée réelle d'une journée à Paris, en heures.
pub fn heures_dans_la_journee(jour: Date) -> i64 {
    let debut = jour
        .to_zoned(jiff::tz::TimeZone::get(PARIS).expect("fuseau connu"))
        .expect("date valide");
    let fin = debut.tomorrow().expect("date valide");
    debut.duration_until(&fin).as_hours()
}

/// « Demain à la même heure » et « dans 24 heures » ne disent pas la même chose.
pub fn demain_et_24_heures(depuis: &Zoned) -> (Zoned, Zoned) {
    (
        depuis.checked_add(1.day()).expect("date valide"),
        depuis.checked_add(24.hours()).expect("date valide"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn l_heure_qui_n_existe_pas() {
        assert_eq!(
            rappel(date(2026, 3, 28)).strftime("%H:%M %Z").to_string(),
            "02:30 CET"
        );
        // Dans la nuit du 29 mars 2026, Paris passe de 2 h à 3 h : 2 h 30 n'existe pas.
        assert_eq!(
            rappel(date(2026, 3, 29)).strftime("%H:%M %Z").to_string(),
            "03:30 CEST"
        );
    }

    #[test]
    fn des_jours_de_23_et_25_heures() {
        assert_eq!(heures_dans_la_journee(date(2026, 3, 28)), 24);
        assert_eq!(heures_dans_la_journee(date(2026, 3, 29)), 23);
        assert_eq!(heures_dans_la_journee(date(2026, 10, 25)), 25);
    }

    #[test]
    fn demain_n_est_pas_toujours_dans_24_heures() {
        let samedi: Zoned = "2026-03-28T18:00[Europe/Paris]".parse().unwrap();
        let (demain, dans_24h) = demain_et_24_heures(&samedi);
        assert_eq!(demain.strftime("%a %H:%M").to_string(), "Sun 18:00");
        assert_eq!(dans_24h.strftime("%a %H:%M").to_string(), "Sun 19:00");
    }
}
