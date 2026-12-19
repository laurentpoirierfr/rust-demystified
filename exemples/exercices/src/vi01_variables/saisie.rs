//! VI.1.3 : nettoyer la saisie d'une quantité, en masquant la variable.

/// La quantité tapée dans le formulaire du panier : espaces autour acceptés,
/// zéro refusé. Chaque étape masque la précédente, sous le même nom.
pub fn lire_quantite(saisie: &str) -> Option<u32> {
    let saisie = saisie.trim();
    let saisie: u32 = saisie.parse().ok()?;
    if saisie == 0 { None } else { Some(saisie) }
}

#[cfg(test)]
mod tests {
    use super::lire_quantite;

    #[test]
    fn espaces_acceptes() {
        assert_eq!(lire_quantite(" 12 "), Some(12));
    }

    #[test]
    fn zero_et_texte_refuses() {
        assert_eq!(lire_quantite("0"), None);
        assert_eq!(lire_quantite("douze"), None);
        assert_eq!(lire_quantite("-3"), None);
    }
}
