//! La balance qui pèse les colis à l'entrepôt : des mesures brutes du
//! capteur, lissées, tarées, converties en grammes, et un poids annoncé
//! seulement quand il est stable. Ni allocation, ni système d'exploitation.
#![no_std]

use heapless::Deque;

/// Les `N` dernières mesures brutes du capteur.
pub struct Balance<const N: usize> {
    mesures: Deque<u16, N>,
    tare: u16,
    /// Milligrammes par unité du convertisseur analogique-numérique.
    mg_par_unite: u32,
}

impl<const N: usize> Balance<N> {
    pub const fn new(mg_par_unite: u32) -> Self {
        Balance {
            mesures: Deque::new(),
            tare: 0,
            mg_par_unite,
        }
    }

    /// Ajoute une mesure ; la plus ancienne sort quand la file est pleine.
    pub fn mesurer(&mut self, brute: u16) {
        if self.mesures.is_full() {
            self.mesures.pop_front();
        }
        // Ne peut pas échouer : une place vient d'être libérée.
        let _ = self.mesures.push_back(brute);
    }

    /// La moyenne des mesures, ou rien tant que la file n'est pas pleine.
    pub fn moyenne(&self) -> Option<u16> {
        if !self.mesures.is_full() {
            return None;
        }
        let somme: u32 = self.mesures.iter().map(|&m| m as u32).sum();
        Some((somme / N as u32) as u16)
    }

    /// Le plateau vide devient le zéro.
    pub fn tarer(&mut self) {
        if let Some(m) = self.moyenne() {
            self.tare = m;
        }
    }

    /// Le poids en grammes, si les mesures sont stables (écart maximal de
    /// `tolerance` unités).
    pub fn poids_stable(&self, tolerance: u16) -> Option<u32> {
        let moyenne = self.moyenne()?;
        let (min, max) = self
            .mesures
            .iter()
            .fold((u16::MAX, 0), |(a, b), &m| (a.min(m), b.max(m)));
        if max - min > tolerance {
            return None;
        }
        Some(moyenne.saturating_sub(self.tare) as u32 * self.mg_par_unite / 1000)
    }
}

#[cfg(test)]
mod tests {
    use super::Balance;

    #[test]
    fn un_colis_de_1200_grammes() {
        // 4 mesures lissées, 2 grammes par unité du convertisseur.
        let mut b: Balance<4> = Balance::new(2000);
        for m in [100, 101, 99, 100] {
            b.mesurer(m);
        }
        b.tarer();
        assert_eq!(b.poids_stable(3), Some(0));
        // Le colis est posé : les mesures bougent, rien n'est annoncé.
        b.mesurer(400);
        b.mesurer(690);
        assert_eq!(b.poids_stable(3), None);
        for m in [700, 701, 699, 700] {
            b.mesurer(m);
        }
        assert_eq!(b.poids_stable(3), Some(1200));
    }

    #[test]
    fn rien_avant_la_premiere_file_pleine() {
        let mut b: Balance<8> = Balance::new(2000);
        b.mesurer(100);
        assert_eq!(b.moyenne(), None);
    }
}
