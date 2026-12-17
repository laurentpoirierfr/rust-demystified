//! Chapitre III.1 : les libellés de produits.

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// Une clé de recherche : forme NFC, minuscules.
pub fn cle(libelle: &str) -> String {
    libelle.nfc().collect::<String>().to_lowercase()
}

/// Un identifiant d'URL : sans accents, minuscules, mots séparés par « - ».
pub fn slug(libelle: &str) -> String {
    let mut slug = String::with_capacity(libelle.len());
    for c in libelle.nfd().filter(|c| !is_combining_mark(*c)) {
        match c {
            'a'..='z' | '0'..='9' => slug.push(c),
            'A'..='Z' => slug.push(c.to_ascii_lowercase()),
            'œ' | 'Œ' => slug.push_str("oe"),
            'æ' | 'Æ' => slug.push_str("ae"),
            'ß' => slug.push_str("ss"),
            _ => {
                if !slug.is_empty() && !slug.ends_with('-') {
                    slug.push('-');
                }
            }
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    slug
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs() {
        assert_eq!(slug("Théière en fonte, 1,2 L"), "theiere-en-fonte-1-2-l");
        assert_eq!(slug("Œuf à la coque"), "oeuf-a-la-coque");
        assert_eq!(slug("  --Café--  "), "cafe");
    }
}
