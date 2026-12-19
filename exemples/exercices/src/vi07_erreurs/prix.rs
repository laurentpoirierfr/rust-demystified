//! VI.7.1 : lire un prix, et dire pourquoi on ne peut pas.

use std::fmt;

/// Pourquoi un texte n'est pas un prix.
#[derive(Debug, PartialEq)]
pub enum ErreurPrix {
    Vide,
    Illisible(String),
    TropDeDecimales(String),
}

impl fmt::Display for ErreurPrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErreurPrix::Vide => write!(f, "prix vide"),
            ErreurPrix::Illisible(t) => write!(f, "prix illisible : {t:?}"),
            ErreurPrix::TropDeDecimales(t) => write!(f, "plus de deux décimales : {t:?}"),
        }
    }
}

impl std::error::Error for ErreurPrix {}

/// « 34,90 », « 34.9 » ou « 34 » en centimes.
pub fn lire_prix(texte: &str) -> Result<u64, ErreurPrix> {
    let texte = texte.trim();
    if texte.is_empty() {
        return Err(ErreurPrix::Vide);
    }
    let illisible = || ErreurPrix::Illisible(texte.to_string());
    let (euros, centimes) = texte.split_once([',', '.']).unwrap_or((texte, ""));
    if centimes.len() > 2 {
        return Err(ErreurPrix::TropDeDecimales(texte.to_string()));
    }
    let euros: u64 = euros.parse().map_err(|_| illisible())?;
    let centimes: u64 = match centimes.len() {
        0 => 0,
        1 => centimes.parse::<u64>().map_err(|_| illisible())? * 10,
        _ => centimes.parse().map_err(|_| illisible())?,
    };
    Ok(euros * 100 + centimes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_formes_acceptees() {
        assert_eq!(lire_prix("34,90"), Ok(3490));
        assert_eq!(lire_prix(" 34.9 "), Ok(3490));
        assert_eq!(lire_prix("34"), Ok(3400));
        assert_eq!(lire_prix("0,05"), Ok(5));
    }

    #[test]
    fn chaque_refus_a_sa_raison() {
        assert_eq!(lire_prix(""), Err(ErreurPrix::Vide));
        assert_eq!(
            lire_prix("34,905"),
            Err(ErreurPrix::TropDeDecimales("34,905".into()))
        );
        assert_eq!(
            lire_prix("trente"),
            Err(ErreurPrix::Illisible("trente".into()))
        );
        assert_eq!(
            lire_prix("-3").unwrap_err().to_string(),
            "prix illisible : \"-3\""
        );
    }
}
