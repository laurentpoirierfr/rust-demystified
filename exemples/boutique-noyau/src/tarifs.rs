//! Les règles de remise : privées, elles peuvent changer sans prévenir.

/// 5 % à partir de 10 articles.
pub(crate) fn remise_quantite(brut: u32, articles: u32) -> u32 {
    if articles >= 10 { brut * 5 / 100 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pas_de_remise_sous_dix_articles() {
        assert_eq!(remise_quantite(10_000, 9), 0);
        assert_eq!(remise_quantite(10_000, 10), 500);
    }
}
