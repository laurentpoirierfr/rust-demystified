//! VI.7.2 : propager avec `?`, sans perdre la cause.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

use super::prix::{ErreurPrix, lire_prix};

/// Pourquoi une ligne « référence;quantité;prix » est refusée.
#[derive(Debug)]
pub enum ErreurLigne {
    Champs(usize),
    Quantite(ParseIntError),
    Prix(ErreurPrix),
}

impl fmt::Display for ErreurLigne {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErreurLigne::Champs(n) => write!(f, "3 champs attendus, {n} trouvés"),
            ErreurLigne::Quantite(_) => write!(f, "quantité illisible"),
            ErreurLigne::Prix(_) => write!(f, "prix illisible"),
        }
    }
}

impl Error for ErreurLigne {
    /// La cause, pour qui veut remonter la chaîne.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ErreurLigne::Champs(_) => None,
            ErreurLigne::Quantite(e) => Some(e),
            ErreurLigne::Prix(e) => Some(e),
        }
    }
}

impl From<ParseIntError> for ErreurLigne {
    fn from(e: ParseIntError) -> Self {
        ErreurLigne::Quantite(e)
    }
}

impl From<ErreurPrix> for ErreurLigne {
    fn from(e: ErreurPrix) -> Self {
        ErreurLigne::Prix(e)
    }
}

/// Une ligne de commande : référence, quantité, prix unitaire en centimes.
pub fn lire_ligne(ligne: &str) -> Result<(String, u32, u64), ErreurLigne> {
    let champs: Vec<&str> = ligne.split(';').collect();
    let [reference, quantite, prix] = champs[..] else {
        return Err(ErreurLigne::Champs(champs.len()));
    };
    let quantite: u32 = quantite.trim().parse()?;
    let prix = lire_prix(prix)?;
    Ok((reference.trim().to_string(), quantite, prix))
}

/// Le message et toutes ses causes, sur une ligne.
pub fn raconter(e: &dyn Error) -> String {
    let mut texte = e.to_string();
    let mut cause = e.source();
    while let Some(c) = cause {
        texte += &format!(" : {c}");
        cause = c.source();
    }
    texte
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_ligne_valide() {
        assert_eq!(
            lire_ligne("CAF-0042;3;34,90").unwrap(),
            ("CAF-0042".to_string(), 3, 3490)
        );
    }

    #[test]
    fn la_cause_est_gardee() {
        let e = lire_ligne("CAF-0042;trois;34,90").unwrap_err();
        assert!(matches!(e, ErreurLigne::Quantite(_)));
        assert_eq!(
            raconter(&e),
            "quantité illisible : invalid digit found in string"
        );
        let e = lire_ligne("CAF-0042;3;34,905").unwrap_err();
        assert_eq!(
            raconter(&e),
            "prix illisible : plus de deux décimales : \"34,905\""
        );
        assert_eq!(
            raconter(&lire_ligne("CAF-0042;3").unwrap_err()),
            "3 champs attendus, 2 trouvés"
        );
    }
}
