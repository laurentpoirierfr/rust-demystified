//! VI.5.3 : importer un fichier de prix sans copier le texte.

/// Une ligne du fichier « référence;nom;prix », qui emprunte le texte lu.
#[derive(Debug, PartialEq)]
pub struct LigneImport<'a> {
    pub reference: &'a str,
    pub nom: &'a str,
    pub prix_centimes: u32,
}

/// Une ligne, ou `None` si elle est mal formée.
pub fn analyser(ligne: &str) -> Option<LigneImport<'_>> {
    let mut champs = ligne.split(';');
    let reference = champs.next()?.trim();
    let nom = champs.next()?.trim();
    let prix_centimes = champs.next()?.trim().parse().ok()?;
    if champs.next().is_some() {
        return None;
    }
    Some(LigneImport {
        reference,
        nom,
        prix_centimes,
    })
}

/// Les lignes valides du fichier, dans l'ordre.
pub fn importer(texte: &str) -> Vec<LigneImport<'_>> {
    texte.lines().filter_map(analyser).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FICHIER: &str =
        "CAF-0042;Moulin à café manuel;3490\nligne abîmée\nTHE-0007 ; Théière en fonte ; 4590\n";

    #[test]
    fn deux_lignes_valides() {
        let lignes = importer(FICHIER);
        assert_eq!(lignes.len(), 2);
        assert_eq!(
            lignes[1],
            LigneImport {
                reference: "THE-0007",
                nom: "Théière en fonte",
                prix_centimes: 4590
            }
        );
    }

    #[test]
    fn rien_n_est_copie() {
        let lignes = importer(FICHIER);
        let debut = FICHIER.as_ptr() as usize;
        let nom = lignes[0].nom.as_ptr() as usize;
        assert!(nom >= debut && nom < debut + FICHIER.len());
    }

    #[test]
    fn champ_en_trop_refuse() {
        assert_eq!(analyser("CAF-0042;Moulin;3490;en trop"), None);
    }
}
