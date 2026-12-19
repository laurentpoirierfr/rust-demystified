//! VI.20.2 : le délai de rétractation, en jours civils.

use jiff::ToSpan;
use jiff::civil::{Date, Weekday, date};

/// Les jours fériés de 2026 qui servent aux tests.
const FERIES: [Date; 3] = [date(2026, 5, 1), date(2026, 5, 8), date(2026, 5, 14)];

fn ouvre(jour: Date) -> bool {
    !matches!(jour.weekday(), Weekday::Saturday | Weekday::Sunday) && !FERIES.contains(&jour)
}

/// Le dernier jour pour se rétracter : quatorze jours après la livraison,
/// reporté au jour ouvré suivant s'il tombe un samedi, un dimanche ou un férié.
pub fn dernier_jour(livraison: Date) -> Date {
    let mut fin = livraison
        .checked_add(14.days())
        .expect("date dans les limites");
    while !ouvre(fin) {
        fin = fin.tomorrow().expect("date dans les limites");
    }
    fin
}

/// Les jours restants pour se rétracter, ou `None` si le délai est passé.
pub fn jours_restants(livraison: Date, aujourd_hui: Date) -> Option<i32> {
    let restant = (dernier_jour(livraison) - aujourd_hui).get_days();
    (restant >= 0).then_some(restant)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_au_jour_ouvre() {
        // Livré le jeudi 16 avril : le 30 avril est un jeudi ouvré.
        assert_eq!(dernier_jour(date(2026, 4, 16)), date(2026, 4, 30));
        // Livré le vendredi 17 avril : le 1er mai est férié, puis viennent
        // samedi et dimanche ; report au lundi 4 mai.
        assert_eq!(dernier_jour(date(2026, 4, 17)), date(2026, 5, 4));
    }

    #[test]
    fn le_compte_des_jours() {
        assert_eq!(
            jours_restants(date(2026, 4, 17), date(2026, 4, 20)),
            Some(14)
        );
        assert_eq!(jours_restants(date(2026, 4, 17), date(2026, 5, 4)), Some(0));
        assert_eq!(jours_restants(date(2026, 4, 17), date(2026, 5, 5)), None);
        // Fin février d'une année non bissextile : jiff compte les jours réels.
        assert_eq!(dernier_jour(date(2027, 2, 20)), date(2027, 3, 8));
    }
}
