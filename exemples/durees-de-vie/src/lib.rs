//! Chapitre II.5 : des références qui ne survivent pas à ce qu'elles
//! empruntent.

/// Une ligne de commande, propriétaire de son nom de produit.
#[derive(Debug)]
pub struct Ligne {
    pub produit: String,
    pub quantite: u32,
    pub centimes: u32,
}

impl Ligne {
    pub fn montant(&self) -> u32 {
        self.quantite * self.centimes
    }
}

/// Une commande et ses lignes.
#[derive(Debug)]
pub struct Commande {
    pub numero: u32,
    pub lignes: Vec<Ligne>,
}

/// La ligne la plus chère de deux commandes : le résultat emprunte à l'une
/// ou à l'autre, il ne peut survivre à aucune des deux.
pub fn plus_chere<'a>(a: &'a Commande, b: &'a Commande) -> Option<&'a Ligne> {
    a.lignes.iter().chain(&b.lignes).max_by_key(|l| l.montant())
}

/// Le nom du premier produit : une seule référence en entrée, la durée de vie
/// du résultat se déduit sans annotation (élision).
pub fn premier_produit(commande: &Commande) -> Option<&str> {
    commande.lignes.first().map(|l| l.produit.as_str())
}

/// Une étiquette de prix : elle emprunte le nom du produit au lieu de le
/// copier. Elle ne peut pas survivre au texte qu'elle emprunte.
#[derive(Debug)]
pub struct Etiquette<'a> {
    pub produit: &'a str,
    pub centimes: u32,
}

/// Une ligne de catalogue qui emprunte ses champs au texte importé.
#[derive(Debug)]
pub struct LigneEmpruntee<'a> {
    pub reference: &'a str,
    pub produit: &'a str,
    pub centimes: u32,
}

/// La même ligne, propriétaire de ses champs.
#[derive(Debug)]
pub struct LignePossedee {
    pub reference: String,
    pub produit: String,
    pub centimes: u32,
}

/// Découpe une ligne « référence;produit;prix » en empruntant au texte.
pub fn lire_empruntee(ligne: &str) -> Option<LigneEmpruntee<'_>> {
    let mut champs = ligne.split(';');
    Some(LigneEmpruntee {
        reference: champs.next()?,
        produit: champs.next()?,
        centimes: champs.next()?.parse().ok()?,
    })
}

/// Découpe la même ligne en copiant ses champs.
pub fn lire_possedee(ligne: &str) -> Option<LignePossedee> {
    let l = lire_empruntee(ligne)?;
    Some(LignePossedee {
        reference: l.reference.to_string(),
        produit: l.produit.to_string(),
        centimes: l.centimes,
    })
}

/// Le texte d'un catalogue de `n` lignes, toujours le même.
pub fn catalogue(n: usize) -> String {
    let familles = [
        "Café en grains",
        "Thé vert",
        "Filtre papier",
        "Moulin manuel",
        "Tasse",
    ];
    let mut texte = String::new();
    for i in 0..n {
        let famille = familles[i % familles.len()];
        texte.push_str(&format!(
            "REF-{i:07};{famille} n°{i};{}\n",
            100 + (i * 37) % 9000
        ));
    }
    texte
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_deux_lectures_concordent() {
        let texte = catalogue(10);
        for ligne in texte.lines() {
            let (e, p) = (
                lire_empruntee(ligne).unwrap(),
                lire_possedee(ligne).unwrap(),
            );
            assert_eq!(
                (e.reference, e.produit, e.centimes),
                (p.reference.as_str(), p.produit.as_str(), p.centimes)
            );
        }
    }
}
