//! Chapitre II.17 : appeler la bibliothèque C de taxes, derrière une API sûre.

use std::ffi::{CStr, CString, c_char, c_int};

/// La structure C, avec la même disposition en mémoire.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Facture {
    pub ht: u32,
    pub tva: u32,
    pub ttc: u32,
}

// Les déclarations : le compilateur ne peut pas vérifier qu'elles
// correspondent au C. D'où `unsafe extern`.
unsafe extern "C" {
    fn taxes_taux(pays: *const c_char) -> i32;
    fn taxes_facturer(pays: *const c_char, ht: u32, facture: *mut Facture) -> c_int;
    fn taxes_total_tva(montants: *const u32, n: usize, taux: i32) -> u64;
    fn taxes_mention(pays: *const c_char) -> *mut c_char;
    fn taxes_liberer(mention: *mut c_char);
}

/// Une erreur de l'API sûre.
#[derive(Debug, PartialEq)]
pub enum ErreurTaxes {
    PaysInconnu(String),
    PaysInvalide,
}

fn pays_c(pays: &str) -> Result<CString, ErreurTaxes> {
    // Une chaîne C se termine par un octet nul : il ne peut pas y en avoir
    // un au milieu.
    CString::new(pays).map_err(|_| ErreurTaxes::PaysInvalide)
}

/// Le taux de TVA d'un pays, en pour mille.
pub fn taux(pays: &str) -> Result<u32, ErreurTaxes> {
    let pays_c = pays_c(pays)?;
    // SAFETY : pays_c est une chaîne C valide, terminée par un nul, qui vit
    // jusqu'à la fin de l'appel ; taxes_taux ne la garde pas.
    let taux = unsafe { taxes_taux(pays_c.as_ptr()) };
    u32::try_from(taux).map_err(|_| ErreurTaxes::PaysInconnu(pays.to_string()))
}

/// Une facture complète.
pub fn facturer(pays: &str, ht: u32) -> Result<Facture, ErreurTaxes> {
    let pays_c = pays_c(pays)?;
    let mut facture = Facture::default();
    // SAFETY : pays_c est valide pendant l'appel ; &mut facture est un
    // pointeur valide vers une Facture #[repr(C)], que le C remplit.
    let code = unsafe { taxes_facturer(pays_c.as_ptr(), ht, &mut facture) };
    if code == 0 {
        Ok(facture)
    } else {
        Err(ErreurTaxes::PaysInconnu(pays.to_string()))
    }
}

/// La TVA totale d'une liste de montants.
pub fn total_tva(montants: &[u32], taux: u32) -> u64 {
    // SAFETY : le pointeur et la longueur viennent de la même tranche ; le C
    // ne lit que n éléments et ne garde pas le pointeur.
    unsafe { taxes_total_tva(montants.as_ptr(), montants.len(), taux as i32) }
}

/// La mention légale, copiée dans une String Rust ; la mémoire C est rendue.
pub fn mention(pays: &str) -> Result<String, ErreurTaxes> {
    taux(pays)?; // le C ne vérifie pas le pays : on le fait avant
    let pays_c = pays_c(pays)?;
    // SAFETY : pays_c est valide pendant l'appel.
    let brut = unsafe { taxes_mention(pays_c.as_ptr()) };
    if brut.is_null() {
        return Err(ErreurTaxes::PaysInconnu(pays.to_string()));
    }
    // SAFETY : brut est une chaîne C terminée par un nul, allouée par le C ;
    // on la copie avant de la rendre, une seule fois, à taxes_liberer.
    let texte = unsafe { CStr::from_ptr(brut) }
        .to_string_lossy()
        .into_owned();
    unsafe { taxes_liberer(brut) };
    Ok(texte)
}

pub mod sur;

/// La même somme, en Rust, pour comparer.
pub fn total_tva_rust(montants: &[u32], taux: u32) -> u64 {
    montants
        .iter()
        .map(|&m| (m as u64 * taux as u64 + 500) / 1000)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_c_et_le_rust_concordent() {
        let montants: Vec<u32> = (0..10_000).map(|i| i * 37 % 9999).collect();
        assert_eq!(total_tva(&montants, 200), total_tva_rust(&montants, 200));
        assert_eq!(facturer("FR", 3490).unwrap().ttc, 4188);
        assert_eq!(taux("XX"), Err(ErreurTaxes::PaysInconnu("XX".into())));
    }
}
