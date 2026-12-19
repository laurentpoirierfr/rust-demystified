//! VI.17.2 : appeler `strlen` de la bibliothèque C.

use std::ffi::{CString, NulError, c_char};

unsafe extern "C" {
    /// `size_t strlen(const char *s)`, de la libc.
    fn strlen(s: *const c_char) -> usize;
}

/// La longueur en octets du libellé, mesurée par la libc. Un libellé qui
/// contient un octet nul ne peut pas devenir une chaîne C.
pub fn longueur_c(libelle: &str) -> Result<usize, NulError> {
    let c = CString::new(libelle)?;
    // SAFETY : `c` est terminée par un octet nul et vit jusqu'à la fin de
    // l'appel ; `strlen` ne fait que lire.
    Ok(unsafe { strlen(c.as_ptr()) })
}

#[cfg(test)]
mod tests {
    use super::longueur_c;

    #[test]
    fn des_octets_pas_des_caracteres() {
        assert_eq!(longueur_c("Moulin"), Ok(6));
        // « é » fait deux octets en UTF-8.
        assert_eq!(longueur_c("Théière"), Ok(9));
    }

    #[test]
    fn octet_nul_refuse() {
        let e = longueur_c("Moulin\0caché").unwrap_err();
        assert_eq!(e.nul_position(), 6);
    }
}
