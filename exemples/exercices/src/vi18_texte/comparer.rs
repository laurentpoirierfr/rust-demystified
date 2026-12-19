//! VI.18.1 : deux libellés identiques à l'œil.

use unicode_normalization::UnicodeNormalization;

/// La clé de comparaison d'un libellé : forme normale NFC, minuscules,
/// espaces de bord retirés et espaces intérieurs réduits à un seul.
pub fn cle(libelle: &str) -> String {
    let nfc: String = libelle.nfc().collect();
    nfc.to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Les libellés du catalogue sans doublons, dans l'ordre de première apparition.
pub fn sans_doublons<'a>(libelles: &[&'a str]) -> Vec<&'a str> {
    let mut vus = std::collections::HashSet::new();
    libelles
        .iter()
        .copied()
        .filter(|l| vus.insert(cle(l)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMPOSE: &str = "Caf\u{e9}"; // « é » en un point de code
    const DECOMPOSE: &str = "Cafe\u{301}"; // « e » suivi de l'accent aigu combinant

    #[test]
    fn deux_formes_d_un_e_accent() {
        assert_ne!(COMPOSE, DECOMPOSE);
        assert_eq!((COMPOSE.len(), DECOMPOSE.len()), (5, 6));
        assert_eq!(cle(COMPOSE), cle(DECOMPOSE));
        assert_eq!(cle("  CAFÉ   moulu "), "café moulu");
    }

    #[test]
    fn doublons_retires() {
        assert_eq!(
            sans_doublons(&[COMPOSE, "Thé", DECOMPOSE, "THÉ"]),
            [COMPOSE, "Thé"]
        );
    }
}
