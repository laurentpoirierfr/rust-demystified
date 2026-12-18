//! La règle de promotion, et une vérification de référence produit,
//! exportées vers JavaScript. wasm-bindgen génère le code d'appel et les
//! types TypeScript : le navigateur calcule la remise sans aller-retour au
//! serveur, avec le même code que le serveur.

use wasm_bindgen::prelude::*;

/// La remise, en centimes, pour une quantité d'un produit.
#[wasm_bindgen]
pub fn remise(prix_centimes: u32, quantite: u32) -> u32 {
    promotions::remise(prix_centimes as u64, quantite) as u32
}

/// Une référence produit : trois majuscules, un tiret, quatre chiffres.
#[wasm_bindgen(js_name = referenceValide)]
pub fn reference_valide(reference: &str) -> bool {
    let (lettres, chiffres) = match reference.split_once('-') {
        Some(parts) => parts,
        None => return false,
    };
    lettres.len() == 3
        && lettres.chars().all(|c| c.is_ascii_uppercase())
        && chiffres.len() == 4
        && chiffres.chars().all(|c| c.is_ascii_digit())
}

/// Le message affiché sous le panier.
#[wasm_bindgen(js_name = messagePanier)]
pub fn message_panier(prix_centimes: u32, quantite: u32) -> String {
    match remise(prix_centimes, quantite) {
        0 => format!(
            "Encore {} article(s) pour 10 % de remise",
            10u32.saturating_sub(quantite)
        ),
        r => format!("Vous économisez {},{:02} €", r / 100, r % 100),
    }
}
