//! Chapitre II.1 : la fiche produit du moulin, et le calcul du stock.

/// Retire `quantite` du stock, sans vérification : déborde si la quantité
/// dépasse le stock.
// Le #[inline(never)] empêche le compilateur de calculer le résultat à la
// compilation : la démonstration montre ce qui se passe à l'exécution.
#[inline(never)]
pub fn retirer(stock: u32, quantite: u32) -> u32 {
    stock - quantite
}

/// Retire `quantite` du stock, ou rend `None` si le stock ne suffit pas.
///
/// ```
/// assert_eq!(variables::retirer_verifie(1, 2), None);
/// assert_eq!(variables::retirer_verifie(3, 2), Some(1));
/// ```
pub fn retirer_verifie(stock: u32, quantite: u32) -> Option<u32> {
    stock.checked_sub(quantite)
}
