---
title: "VI.19.3 Le fichier et la ligne"
weight: 3
---

# VI.19.3 Le fichier et la ligne

*Reprend le chapitre [III.2 Fichiers et flux](../../../../bibliotheque/fichiers/) · `Path`, `PathBuf`, erreur avec contexte*

## L'énoncé

Écrire `charger(chemin: &Path) -> Result<Vec<u64>, ErreurTarifs>`, qui lit un prix en centimes par ligne. Une erreur de lecture doit dire le fichier et la cause ; un prix illisible, le fichier, le numéro de ligne et le texte fautif : « fournisseur.txt, ligne 2 : prix illisible "34,90" ».

## Les tests à faire passer

Ils sont dans [`src/vi19_fichiers/chemins.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi19_fichiers/chemins.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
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
```

{{% details title="Un indice" %}}
Garder le chemin dans l'erreur demande un `PathBuf`, possédé : `chemin.to_path_buf()`. `enumerate` donne le numéro de ligne, à partir de zéro.
{{% /details %}}

{{% details title="La solution" %}}
```rust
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
```

`io::Error` seule dirait « No such file or directory », sans dire lequel : l'erreur garde le chemin et la cause, et `Display` assemble le message. `file_name()` raccourcit le chemin pour le message, `display()` sert de repli pour un chemin sans nom de fichier. Le second test lit un fichier en Latin-1 : `read_to_string` refuse l'octet 0xE9, qui n'est pas de l'UTF-8 valide, avec `InvalidData`. Pour accepter ces fichiers, il faut lire des octets et les décoder, avec une crate comme encoding_rs (chapitre III.2).

Sortie du script [`demo.sh`](../lire/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi19_fichiers::chemins::
   test vi19_fichiers::chemins::tests::les_messages ... ok
   test vi19_fichiers::chemins::tests::un_fichier_en_latin1 ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Une fonction qui prend `R: BufRead` ou `W: Write` plutôt qu'un chemin se teste en mémoire, avec `&[u8]` ou `Vec<u8>`, et sert aussi pour un fichier, une socket ou l'entrée standard.
- `BufWriter` rend ses erreurs au vidage : `into_inner()` ou `flush()` explicites les rendent, sa destruction les ignore.
- Une erreur d'entrée-sortie seule ne dit pas quel fichier ; l'envelopper avec le chemin et le numéro de ligne rend le message utile à qui le lit.
