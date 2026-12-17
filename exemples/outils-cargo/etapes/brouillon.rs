// Brouillon ajouté à noyau/src/lib.rs par demo.sh (chapitre I.6.2) : du code
// qui compile et qui marche, mais que rustfmt et clippy relisent.

/// Le montant de la plus grosse ligne d'une commande (voir aussi [`Rapport::totale`]).
pub fn plus_grosse_ligne(commande: &Vec<Ligne>) -> Option<Decimal> {
    if commande.len() == 0 { return None; }
    let mut max = commande[0].montant().clone();
    for i in 1..commande.len() {
        if commande[i].montant() > max { max = commande[i].montant(); }
    }
    return Some(max);
}
