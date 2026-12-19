//! L'interface C des règles de prix. Tout ce qui traverse la frontière est
//! un type C : entiers, pointeurs, chaînes terminées par un zéro. Le panier
//! reste un type Rust, que C ne voit que par un pointeur opaque.

use std::ffi::{CStr, c_char};

use boutique_tarif::Panier;

/// La remise, en centimes : 10 % à partir de 10 articles, 15 % à partir de 50.
#[unsafe(no_mangle)]
pub extern "C" fn boutique_remise(prix_centimes: u64, quantite: u32) -> u64 {
    boutique_tarif::remise(prix_centimes, quantite)
}

/// Un panier, opaque pour C.
pub struct BoutiquePanier(Panier);

/// Crée un panier vide, à libérer par boutique_panier_liberer.
#[unsafe(no_mangle)]
pub extern "C" fn boutique_panier_nouveau() -> *mut BoutiquePanier {
    Box::into_raw(Box::new(BoutiquePanier(Panier::default())))
}

/// Ajoute une ligne. Rend 0, ou -1 si la référence est invalide.
///
/// # Safety
/// `panier` vient de boutique_panier_nouveau ; `reference` est une chaîne C
/// terminée par un zéro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn boutique_panier_ajouter(
    panier: *mut BoutiquePanier,
    reference: *const c_char,
    prix_centimes: u64,
    quantite: u32,
) -> i32 {
    let (Some(panier), false) = (unsafe { panier.as_mut() }, reference.is_null()) else {
        return -1;
    };
    let Ok(reference) = unsafe { CStr::from_ptr(reference) }.to_str() else {
        return -1;
    };
    match panier.0.ajouter(reference, prix_centimes, quantite) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// Le total du panier, remise comprise, en centimes.
///
/// # Safety
/// `panier` vient de boutique_panier_nouveau.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn boutique_panier_total(panier: *const BoutiquePanier) -> u64 {
    unsafe { panier.as_ref() }.map_or(0, |p| p.0.total_centimes())
}

/// Libère un panier. NULL est accepté.
///
/// # Safety
/// `panier` vient de boutique_panier_nouveau, et n'est plus utilisé ensuite.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn boutique_panier_liberer(panier: *mut BoutiquePanier) {
    if !panier.is_null() {
        drop(unsafe { Box::from_raw(panier) });
    }
}
