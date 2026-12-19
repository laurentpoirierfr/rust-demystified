//! VI.5.1 : un libellé calculé, un nom emprunté.

/// Un produit du catalogue.
pub struct Produit {
    pub nom: String,
    pub contenance: String,
}

/// Le nom : il existe déjà dans le produit, on peut l'emprunter.
pub fn nom(produit: &Produit) -> &str {
    &produit.nom
}

/// « Nom (contenance) » : un texte nouveau, que la fonction doit rendre
/// par valeur, puisqu'il n'existe nulle part ailleurs.
pub fn libelle(produit: &Produit) -> String {
    format!("{} ({})", produit.nom, produit.contenance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nom_et_libelle() {
        let p = Produit {
            nom: "Thé vert sencha".into(),
            contenance: "100 g".into(),
        };
        assert_eq!(nom(&p), "Thé vert sencha");
        assert_eq!(libelle(&p), "Thé vert sencha (100 g)");
    }
}
