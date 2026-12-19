//! VI.19.1 : lire un journal de commandes ligne à ligne, de n'importe où.

use std::io::{self, BufRead};

/// Le nombre de commandes et leur total, lus dans un journal
/// « numéro;montant_centimes ». Les lignes vides et les commentaires (#) sont ignorés.
pub fn totaliser<R: BufRead>(mut lecteur: R) -> io::Result<(u32, u64)> {
    let (mut nombre, mut total) = (0, 0);
    let mut ligne = String::new();
    // Un seul tampon, réutilisé : aucune allocation par ligne.
    while lecteur.read_line(&mut ligne)? > 0 {
        let l = ligne.trim();
        if !l.is_empty() && !l.starts_with('#') {
            let montant = l.rsplit_once(';').and_then(|(_, m)| m.parse::<u64>().ok());
            let montant = montant.ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("ligne illisible : {l:?}"),
                )
            })?;
            nombre += 1;
            total += montant;
        }
        ligne.clear();
    }
    Ok((nombre, total))
}

#[cfg(test)]
mod tests {
    use super::totaliser;
    use std::fs::{self, File};
    use std::io::BufReader;

    const JOURNAL: &str = "# journal du 3 mars\n1001;3490\n\n1002;890\n1003;4590\n";

    #[test]
    fn depuis_la_memoire() {
        // `&[u8]` implémente `BufRead` : pas besoin de fichier pour tester.
        assert_eq!(totaliser(JOURNAL.as_bytes()).unwrap(), (3, 8970));
    }

    #[test]
    fn depuis_un_fichier() {
        let chemin = std::env::temp_dir().join(format!("vi19-lire-{}.txt", std::process::id()));
        fs::write(&chemin, JOURNAL).unwrap();
        let resultat = totaliser(BufReader::new(File::open(&chemin).unwrap()));
        fs::remove_file(&chemin).unwrap();
        assert_eq!(resultat.unwrap(), (3, 8970));
    }

    #[test]
    fn ligne_illisible() {
        let e = totaliser("1001;34,90\n".as_bytes()).unwrap_err();
        assert_eq!(e.to_string(), "ligne illisible : \"1001;34,90\"");
    }
}
