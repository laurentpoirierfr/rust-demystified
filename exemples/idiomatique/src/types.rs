//! Des nouveaux types : une valeur validée à la construction, et un sens que
//! le compilateur connaît.

use std::fmt;

/// Un montant en centimes. Un nouveau type sur `u64` : même taille, autre sens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Centimes(u64);

/// Une quantité d'articles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quantite(u32);

impl From<u32> for Quantite {
    fn from(n: u32) -> Self {
        Quantite(n)
    }
}

impl Centimes {
    pub const fn new(c: u64) -> Self {
        Centimes(c)
    }

    /// Le prix d'une ligne : seul `Centimes × Quantite` a un sens.
    pub fn fois(self, q: Quantite) -> Centimes {
        Centimes(self.0 * q.0 as u64)
    }
}

impl std::ops::Add for Centimes {
    type Output = Centimes;
    fn add(self, autre: Centimes) -> Centimes {
        Centimes(self.0 + autre.0)
    }
}

impl std::iter::Sum for Centimes {
    fn sum<I: Iterator<Item = Centimes>>(iter: I) -> Centimes {
        iter.fold(Centimes(0), |a, b| a + b)
    }
}

impl fmt::Display for Centimes {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{},{:02} €", self.0 / 100, self.0 % 100)
    }
}

/// Une référence produit valide : trois majuscules, un tiret, quatre chiffres.
/// On ne peut en obtenir une que par `TryFrom`, qui vérifie.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Reference(String);

#[derive(Debug, PartialEq, Eq)]
pub struct ReferenceInvalide(pub String);

impl fmt::Display for ReferenceInvalide {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "référence invalide : {:?}", self.0)
    }
}

impl std::error::Error for ReferenceInvalide {}

impl TryFrom<&str> for Reference {
    type Error = ReferenceInvalide;

    fn try_from(texte: &str) -> Result<Self, Self::Error> {
        let b = texte.as_bytes();
        let valide = b.len() == 8
            && b[..3].iter().all(u8::is_ascii_uppercase)
            && b[3] == b'-'
            && b[4..].iter().all(u8::is_ascii_digit);
        if valide {
            Ok(Reference(texte.to_string()))
        } else {
            Err(ReferenceInvalide(texte.to_string()))
        }
    }
}

impl Reference {
    pub fn rayon(&self) -> &str {
        &self.0[..3]
    }
}

impl AsRef<str> for Reference {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
