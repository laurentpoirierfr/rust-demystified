---
title: "VI.19.1 Le journal des commandes"
weight: 1
---

# VI.19.1 Le journal des commandes

*Reprend le chapitre [III.2 Fichiers et flux](../../../../bibliotheque/fichiers/) · `BufRead`, `read_line`, tampon réutilisé*

## L'énoncé

Écrire `totaliser<R: BufRead>(lecteur: R) -> io::Result<(u32, u64)>`, qui lit un journal « numéro;montant_centimes » ligne à ligne, ignore les lignes vides et les commentaires, et rend une erreur `InvalidData` sur une ligne illisible. La fonction doit servir aussi bien pour un fichier que pour un texte en mémoire.

## Les tests à faire passer

Ils sont dans [`src/vi19_fichiers/lire.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi19_fichiers/lire.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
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
```

{{% details title="Un indice" %}}
`read_line` ajoute la ligne au tampon et rend le nombre d'octets lus, zéro à la fin. Penser à vider le tampon après chaque ligne.
{{% /details %}}

{{% details title="La solution" %}}
```rust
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
```

La fonction ne sait rien des fichiers : elle lit un `BufRead`. Le premier test lui passe `&[u8]`, le second un `BufReader<File>`, sans changer une ligne. `read_line` avec un tampon réutilisé n'alloue qu'au début, là où `lines()` crée une `String` par ligne (la différence mesurée au chapitre III.2). Le journal n'est jamais chargé en entier : la mémoire reste constante, quelle que soit sa taille. `rsplit_once(';')` sépare le montant du dernier point-virgule ; une ligne sans montant lisible devient une erreur `InvalidData` qui la cite.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi19_fichiers::lire::
   test vi19_fichiers::lire::tests::depuis_la_memoire ... ok
   test vi19_fichiers::lire::tests::depuis_un_fichier ... ok
   test vi19_fichiers::lire::tests::ligne_illisible ... ok
   test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
