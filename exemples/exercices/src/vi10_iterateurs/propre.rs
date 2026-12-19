//! VI.10.3 : un itérateur à soi, les créneaux de livraison.

/// Les créneaux d'une journée, de `debut` à `fin` (exclue), par pas de
/// `duree` minutes, en minutes depuis minuit.
pub struct Creneaux {
    prochain: u32,
    fin: u32,
    duree: u32,
}

impl Creneaux {
    pub fn new(debut: u32, fin: u32, duree: u32) -> Self {
        assert!(duree > 0, "un créneau dure au moins une minute");
        Creneaux {
            prochain: debut,
            fin,
            duree,
        }
    }
}

impl Iterator for Creneaux {
    /// Début et fin du créneau, en minutes.
    type Item = (u32, u32);

    fn next(&mut self) -> Option<Self::Item> {
        let fin = self.prochain + self.duree;
        if fin > self.fin {
            return None;
        }
        let creneau = (self.prochain, fin);
        self.prochain = fin;
        Some(creneau)
    }
}

/// « 08:00-10:00 ».
pub fn afficher((debut, fin): (u32, u32)) -> String {
    format!(
        "{:02}:{:02}-{:02}:{:02}",
        debut / 60,
        debut % 60,
        fin / 60,
        fin % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_matinee() {
        let v: Vec<String> = Creneaux::new(8 * 60, 12 * 60 + 30, 120)
            .map(afficher)
            .collect();
        assert_eq!(v, ["08:00-10:00", "10:00-12:00"]);
    }

    #[test]
    fn tous_les_adaptateurs_viennent_avec() {
        // Le troisième créneau d'une demi-heure après 14 h, sauf ceux de 15 h.
        let c = Creneaux::new(14 * 60, 18 * 60, 30)
            .filter(|(d, _)| d / 60 != 15)
            .nth(2);
        assert_eq!(c.map(afficher).as_deref(), Some("16:00-16:30"));
        assert_eq!(Creneaux::new(0, 24 * 60, 60).count(), 24);
    }
}
