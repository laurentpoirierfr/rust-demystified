// Le brouillon après relecture par clippy et rustdoc (chapitre I.6.2).

/// Le montant de la plus grosse ligne d'une commande (voir aussi [`Rapport::total`]).
///
/// ```
/// use noyau::{Ligne, CATALOGUE, plus_grosse_ligne};
///
/// assert_eq!(plus_grosse_ligne(&[]), None);
/// let commande = [
///     Ligne { produit: &CATALOGUE[4], quantite: 3 },
///     Ligne { produit: &CATALOGUE[0], quantite: 1 },
/// ];
/// assert_eq!(plus_grosse_ligne(&commande).unwrap().to_string(), "10.10");
/// ```
pub fn plus_grosse_ligne(commande: &[Ligne]) -> Option<Decimal> {
    commande.iter().map(Ligne::montant).max()
}
