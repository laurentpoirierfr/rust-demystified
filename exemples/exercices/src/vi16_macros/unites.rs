//! VI.16.2 : une macro qui écrit les types d'unités, tous pareils.

use std::fmt;
use std::ops::Add;

/// Pour chaque unité : le type enveloppe, l'addition, et l'affichage avec son symbole.
macro_rules! unites {
    ($($nom:ident => $symbole:literal),+ $(,)?) => {
        $(
            #[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
            pub struct $nom(pub u32);

            impl Add for $nom {
                type Output = $nom;
                fn add(self, autre: $nom) -> $nom {
                    $nom(self.0 + autre.0)
                }
            }

            impl fmt::Display for $nom {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    write!(f, "{} {}", self.0, $symbole)
                }
            }
        )+
    };
}

unites! {
    Grammes => "g",
    Millilitres => "ml",
    Pieces => "pièces",
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trois_types_distincts() {
        assert_eq!((Grammes(250) + Grammes(500)).to_string(), "750 g");
        assert_eq!(Millilitres(330).to_string(), "330 ml");
        assert_eq!(Pieces(6).to_string(), "6 pièces");
        // `Grammes(1) + Millilitres(1)` ne compile pas : ce sont deux types.
    }
}
