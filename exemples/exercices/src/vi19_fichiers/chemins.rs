//! VI.19.3 : une erreur qui dit le fichier et la ligne.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Ce qui empêche de charger un fichier de tarifs.
#[derive(Debug)]
pub enum ErreurTarifs {
    Lecture {
        chemin: PathBuf,
        cause: io::Error,
    },
    Ligne {
        chemin: PathBuf,
        numero: usize,
        texte: String,
    },
}

impl fmt::Display for ErreurTarifs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErreurTarifs::Lecture { chemin, cause } => write!(f, "{} : {cause}", nom(chemin)),
            ErreurTarifs::Ligne {
                chemin,
                numero,
                texte,
            } => {
                write!(
                    f,
                    "{}, ligne {numero} : prix illisible {texte:?}",
                    nom(chemin)
                )
            }
        }
    }
}

impl std::error::Error for ErreurTarifs {}

/// Le nom du fichier seul, pour des messages courts.
fn nom(chemin: &Path) -> String {
    chemin.file_name().map_or_else(
        || chemin.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// Les prix en centimes, un par ligne.
pub fn charger(chemin: &Path) -> Result<Vec<u64>, ErreurTarifs> {
    let texte = fs::read_to_string(chemin).map_err(|cause| ErreurTarifs::Lecture {
        chemin: chemin.to_path_buf(),
        cause,
    })?;
    texte
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| {
            l.trim().parse().map_err(|_| ErreurTarifs::Ligne {
                chemin: chemin.to_path_buf(),
                numero: i + 1,
                texte: l.to_string(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fichier(nom: &str, contenu: &[u8]) -> PathBuf {
        // Un dossier par fichier : les tests peuvent tourner en parallèle.
        let dossier = std::env::temp_dir().join(format!("vi19-{}-{nom}", std::process::id()));
        fs::create_dir_all(&dossier).unwrap();
        let chemin = dossier.join(nom);
        fs::write(&chemin, contenu).unwrap();
        chemin
    }

    #[test]
    fn les_messages() {
        let ok = fichier("tarifs.txt", b"3490\n890\n\n4590\n");
        assert_eq!(charger(&ok).unwrap(), [3490, 890, 4590]);

        let mauvais = fichier("fournisseur.txt", b"3490\n34,90\n");
        assert_eq!(
            charger(&mauvais).unwrap_err().to_string(),
            "fournisseur.txt, ligne 2 : prix illisible \"34,90\""
        );

        let absent = ok.with_file_name("absent.txt");
        let e = charger(&absent).unwrap_err();
        assert!(
            matches!(&e, ErreurTarifs::Lecture { cause, .. } if cause.kind() == io::ErrorKind::NotFound)
        );
        assert!(e.to_string().starts_with("absent.txt : "));
    }

    #[test]
    fn un_fichier_en_latin1() {
        // « Thé » en Latin-1 : l'octet 0xE9 n'est pas de l'UTF-8 valide.
        let latin1 = fichier("latin1.txt", b"Th\xe9\n");
        let e = charger(&latin1).unwrap_err();
        assert!(
            matches!(&e, ErreurTarifs::Lecture { cause, .. } if cause.kind() == io::ErrorKind::InvalidData)
        );
        fs::remove_dir_all(latin1.parent().unwrap()).unwrap();
    }
}
