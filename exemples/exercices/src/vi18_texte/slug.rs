//! VI.18.3 : une adresse web à partir d'un libellé.

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// « Théière en fonte — 1,2 L » devient « theiere-en-fonte-1-2-l » : accents
/// retirés, minuscules, un seul tiret entre deux mots, aucun aux bords.
pub fn slug(libelle: &str) -> String {
    let mut sortie = String::with_capacity(libelle.len());
    let mut tiret = false;
    for c in libelle.nfd().filter(|c| !is_combining_mark(*c)) {
        if c.is_alphanumeric() {
            if tiret && !sortie.is_empty() {
                sortie.push('-');
            }
            tiret = false;
            sortie.extend(c.to_lowercase());
        } else {
            tiret = true;
        }
    }
    sortie
}

#[cfg(test)]
mod tests {
    use super::slug;

    #[test]
    fn des_adresses_propres() {
        assert_eq!(slug("Théière en fonte — 1,2 L"), "theiere-en-fonte-1-2-l");
        assert_eq!(slug("  --Café   moulu!!  "), "cafe-moulu");
        assert_eq!(slug("Œuf à la coque"), "œuf-a-la-coque");
        assert_eq!(slug("!!!"), "");
    }
}
