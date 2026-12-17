//! Chapitre II.4 : lire et modifier le panier sans le prendre.

#[derive(Debug, Clone)]
pub struct Ligne {
    pub produit: String,
    pub quantite: u32,
    pub centimes: u32,
}

#[derive(Debug, Default)]
pub struct Panier {
    pub lignes: Vec<Ligne>,
}

/// Lit le panier : emprunt partagé, `&Panier`.
pub fn total(panier: &Panier) -> u32 {
    panier.lignes.iter().map(|l| l.quantite * l.centimes).sum()
}

/// Lit le panier : emprunt partagé, `&Panier`.
pub fn nombre_articles(panier: &Panier) -> u32 {
    panier.lignes.iter().map(|l| l.quantite).sum()
}

/// Modifie le panier : emprunt exclusif, `&mut Panier`.
pub fn ajouter(panier: &mut Panier, produit: &str, quantite: u32, centimes: u32) {
    panier.lignes.push(Ligne {
        produit: produit.to_string(),
        quantite,
        centimes,
    });
}

/// Rend une référence vers la ligne la plus chère : l'emprunt du résultat
/// prolonge celui du panier.
pub fn plus_chere(panier: &Panier) -> Option<&Ligne> {
    panier.lignes.iter().max_by_key(|l| l.quantite * l.centimes)
}
