//! Les règles de prix de la boutique, écrites une fois.

/// La remise, en centimes : 10 % à partir de 10 articles, 15 % à partir de 50.
pub fn remise(prix_centimes: u64, quantite: u32) -> u64 {
    let total = prix_centimes * quantite as u64;
    match quantite {
        0..10 => 0,
        10..50 => total / 10,
        _ => total * 15 / 100,
    }
}

/// Une référence produit : trois majuscules, un tiret, quatre chiffres.
pub fn reference_valide(texte: &str) -> bool {
    let b = texte.as_bytes();
    b.len() == 8
        && b[..3].iter().all(u8::is_ascii_uppercase)
        && b[3] == b'-'
        && b[4..].iter().all(u8::is_ascii_digit)
}

/// Une référence refusée.
#[derive(Debug, PartialEq)]
pub struct ReferenceInvalide(pub String);

impl std::fmt::Display for ReferenceInvalide {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "référence invalide : {:?}", self.0)
    }
}

impl std::error::Error for ReferenceInvalide {}

/// Un panier : des lignes, et un total remise comprise.
#[derive(Default)]
pub struct Panier {
    lignes: Vec<(String, u64, u32)>,
}

impl Panier {
    /// Ajoute une ligne, si la référence est valide.
    pub fn ajouter(
        &mut self,
        reference: &str,
        prix_centimes: u64,
        quantite: u32,
    ) -> Result<(), ReferenceInvalide> {
        if !reference_valide(reference) {
            return Err(ReferenceInvalide(reference.to_string()));
        }
        self.lignes
            .push((reference.to_string(), prix_centimes, quantite));
        Ok(())
    }

    /// Le total, remise comprise.
    pub fn total_centimes(&self) -> u64 {
        self.lignes
            .iter()
            .map(|(_, p, q)| p * *q as u64 - remise(*p, *q))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regles() {
        assert_eq!(remise(1000, 9), 0);
        assert_eq!(remise(1000, 10), 1000);
        assert!(reference_valide("CAF-0042"));
        assert!(!reference_valide("caf-0042"));
        let mut p = Panier::default();
        p.ajouter("CAF-0042", 3490, 10).unwrap();
        assert_eq!(p.total_centimes(), 31410);
        assert!(p.ajouter("caf-42", 1, 1).is_err());
    }
}
