//! Chapitre II.2 : les frais de port de la boutique.

/// Où va le colis.
#[derive(Debug, Clone, Copy)]
pub enum Destination {
    France,
    UnionEuropeenne,
    Monde,
}

/// Les frais de port en centimes, ou `None` si le colis ne peut pas partir.
///
/// - France : offerts dès 50 €, sinon 4,90 € jusqu'à 500 g, 6,90 € jusqu'à
///   2 kg, 9,90 € au-delà ;
/// - Union européenne : 9,90 €, plus 2 € par kilo entamé au-delà du premier ;
/// - reste du monde : 19,90 € jusqu'à 2 kg, pas d'envoi au-delà.
///
/// ```
/// use expressions::{frais_de_port, Destination};
///
/// assert_eq!(frais_de_port(Destination::France, 300, 1200), Some(490));
/// assert_eq!(frais_de_port(Destination::Monde, 2500, 1200), None);
/// ```
pub fn frais_de_port(destination: Destination, grammes: u32, montant: u32) -> Option<u32> {
    let frais = match (destination, grammes) {
        (Destination::France, _) if montant >= 5000 => 0,
        (Destination::France, 0..=500) => 490,
        (Destination::France, 501..=2000) => 690,
        (Destination::France, _) => 990,
        (Destination::UnionEuropeenne, g) => 990 + 200 * g.saturating_sub(1000).div_ceil(1000),
        (Destination::Monde, 0..=2000) => 1990,
        (Destination::Monde, _) => return None,
    };
    Some(frais)
}

/// Un montant en centimes, écrit en euros : `1990` donne `19,90 €`.
pub fn euros(centimes: u32) -> String {
    format!("{},{:02} €", centimes / 100, centimes % 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn union_europeenne_par_kilo_entame() {
        let frais = |g| frais_de_port(Destination::UnionEuropeenne, g, 0);
        assert_eq!(frais(1000), Some(990));
        assert_eq!(frais(1001), Some(1190));
        assert_eq!(frais(3000), Some(1390));
    }

    #[test]
    fn offerts_en_france_seulement() {
        assert_eq!(frais_de_port(Destination::France, 5000, 5000), Some(0));
        assert_eq!(frais_de_port(Destination::Monde, 500, 9000), Some(1990));
    }
}
