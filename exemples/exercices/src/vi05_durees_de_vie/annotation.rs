//! VI.5.2 : choisir entre deux descriptions, sans copier.

/// La description à afficher : celle de la fiche si elle n'est pas vide,
/// sinon celle du fournisseur. Le résultat emprunte l'une ou l'autre.
pub fn description<'a>(fiche: &'a str, fournisseur: &'a str) -> &'a str {
    if fiche.trim().is_empty() {
        fournisseur
    } else {
        fiche
    }
}

#[cfg(test)]
mod tests {
    use super::description;

    #[test]
    fn la_fiche_d_abord() {
        assert_eq!(
            description("Meule en céramique", "Moulin manuel"),
            "Meule en céramique"
        );
        assert_eq!(description("  ", "Moulin manuel"), "Moulin manuel");
    }

    #[test]
    fn le_resultat_vit_autant_que_les_deux() {
        let fournisseur = String::from("Moulin manuel");
        let choisie;
        {
            let fiche = String::new();
            choisie = description(&fiche, &fournisseur);
            assert_eq!(choisie, "Moulin manuel");
        }
        // Utiliser `choisie` ici serait refusé : `fiche` n'existe plus, et
        // le compilateur ne sait pas laquelle des deux a été choisie.
    }
}
