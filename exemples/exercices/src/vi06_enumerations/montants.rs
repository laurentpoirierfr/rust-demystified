//! VI.6.1 : des centimes et des quantités qu'on ne confond pas.

use std::fmt;

/// Un montant en centimes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Centimes(pub u64);

/// Un nombre d'articles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quantite(pub u32);

/// Le total d'une ligne : un prix fois une quantité donne un prix.
pub fn total_ligne(prix: Centimes, quantite: Quantite) -> Centimes {
    Centimes(prix.0 * quantite.0 as u64)
}

impl fmt::Display for Centimes {
    /// « 34,90 € », comme sur le site.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02} €", self.0 / 100, self.0 % 100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_et_affichage() {
        let total = total_ligne(Centimes(3490), Quantite(3));
        assert_eq!(total, Centimes(10470));
        assert_eq!(total.to_string(), "104,70 €");
        assert_eq!(Centimes(5).to_string(), "0,05 €");
    }
}
