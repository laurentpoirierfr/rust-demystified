//! VI.26.2 : retrouver les numéros de commande dans les messages des clients.

use std::sync::LazyLock;

use regex::Regex;

/// « CMD-2026-001042 », compilé une seule fois, au premier usage.
static NUMERO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bCMD-(?<annee>20\d{2})-(?<rang>\d{6})\b").expect("motif valide")
});

/// Les numéros cités dans un message, sans doublons, dans l'ordre : (année, rang).
pub fn numeros_cites(message: &str) -> Vec<(u16, u32)> {
    let mut vus = Vec::new();
    for c in NUMERO.captures_iter(message) {
        let n = (
            c["annee"].parse().expect("quatre chiffres"),
            c["rang"].parse().expect("six chiffres"),
        );
        if !vus.contains(&n) {
            vus.push(n);
        }
    }
    vus
}

/// Masque les numéros de téléphone français avant d'archiver le message.
pub fn masquer_telephones(message: &str) -> String {
    static TELEPHONE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b0[1-9](?:[ .]?\d{2}){4}\b").expect("motif valide"));
    TELEPHONE.replace_all(message, "[téléphone]").into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MESSAGE: &str = "Bonjour, ma commande CMD-2026-001042 n'est pas arrivée, \
                           contrairement à CMD-2026-000987. Je répète : CMD-2026-001042. \
                           Pas XCMD-2026-000001 ni CMD-2026-12. Appelez-moi au 06 12 34 56 78.";

    #[test]
    fn les_numeros() {
        assert_eq!(numeros_cites(MESSAGE), [(2026, 1042), (2026, 987)]);
    }

    #[test]
    fn les_telephones() {
        assert!(masquer_telephones(MESSAGE).ends_with("Appelez-moi au [téléphone]."));
        assert_eq!(
            masquer_telephones("0612345678 ou 01.23.45.67.89"),
            "[téléphone] ou [téléphone]"
        );
    }
}
