//! VI.6.3 : analyser un code promo.

/// Ce qu'un code promo accorde.
#[derive(Debug, PartialEq)]
pub enum Promo {
    /// Un pourcentage, de 1 à 50.
    Pourcentage(u8),
    /// Un montant en euros, de 1 à 100.
    Montant(u32),
    LivraisonOfferte,
}

/// « PCT20 », « EUR5 » ou « PORT », en majuscules ou non.
pub fn analyser(code: &str) -> Result<Promo, String> {
    let code = code.trim().to_uppercase();
    if code == "PORT" {
        return Ok(Promo::LivraisonOfferte);
    }
    let Some((prefixe, nombre)) = code.split_at_checked(3) else {
        return Err(format!("code trop court : {code}"));
    };
    let Ok(n) = nombre.parse::<u32>() else {
        return Err(format!("nombre illisible : {code}"));
    };
    match (prefixe, n) {
        ("PCT", p @ 1..=50) => Ok(Promo::Pourcentage(p as u8)),
        ("EUR", e @ 1..=100) => Ok(Promo::Montant(e)),
        ("PCT" | "EUR", _) => Err(format!("valeur hors limites : {code}")),
        _ => Err(format!("code inconnu : {code}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_trois_sortes() {
        assert_eq!(analyser("PCT20"), Ok(Promo::Pourcentage(20)));
        assert_eq!(analyser(" eur5 "), Ok(Promo::Montant(5)));
        assert_eq!(analyser("port"), Ok(Promo::LivraisonOfferte));
    }

    #[test]
    fn les_refus_disent_pourquoi() {
        assert_eq!(analyser("PCT80"), Err("valeur hors limites : PCT80".into()));
        assert_eq!(analyser("PC"), Err("code trop court : PC".into()));
        assert_eq!(analyser("EURxx"), Err("nombre illisible : EURXX".into()));
        assert_eq!(analyser("BON10"), Err("code inconnu : BON10".into()));
    }
}
