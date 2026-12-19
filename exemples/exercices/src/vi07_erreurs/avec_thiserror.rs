//! VI.7.3 : les mêmes erreurs, écrites par thiserror.

use super::propagation::{ErreurLigne, lire_ligne};

/// Pourquoi un fichier de commande est refusé. thiserror écrit `Display`,
/// `Error::source` et les `From` à partir des attributs.
#[derive(Debug, thiserror::Error)]
pub enum ErreurImport {
    #[error("fichier vide")]
    Vide,
    #[error("ligne {numero}")]
    Ligne {
        numero: usize,
        #[source]
        cause: ErreurLigne,
    },
}

/// Toutes les lignes, ou la première erreur avec son numéro de ligne.
pub fn importer(texte: &str) -> Result<Vec<(String, u32, u64)>, ErreurImport> {
    let lignes: Vec<&str> = texte.lines().filter(|l| !l.trim().is_empty()).collect();
    if lignes.is_empty() {
        return Err(ErreurImport::Vide);
    }
    lignes
        .iter()
        .enumerate()
        .map(|(i, l)| {
            lire_ligne(l).map_err(|cause| ErreurImport::Ligne {
                numero: i + 1,
                cause,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::propagation::raconter;
    use super::*;

    #[test]
    fn tout_ou_la_premiere_erreur() {
        assert_eq!(
            importer("CAF-0042;3;34,90\nTHE-0007;1;45,90\n")
                .unwrap()
                .len(),
            2
        );
        let e = importer("CAF-0042;3;34,90\nTHE-0007;un;45,90\n").unwrap_err();
        assert_eq!(
            raconter(&e),
            "ligne 2 : quantité illisible : invalid digit found in string"
        );
    }

    #[test]
    fn fichier_vide() {
        assert!(matches!(importer("\n  \n"), Err(ErreurImport::Vide)));
    }
}
