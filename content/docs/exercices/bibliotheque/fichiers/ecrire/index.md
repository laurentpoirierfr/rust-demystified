---
title: "VI.19.2 L'export qui ne perd rien"
weight: 2
---

# VI.19.2 L'export qui ne perd rien

*Reprend le chapitre [III.2 Fichiers et flux](../../../../bibliotheque/fichiers/) · `BufWriter`, `into_inner`, erreur au vidage*

## L'énoncé

Écrire `exporter<W: Write>(sortie: W, commandes) -> io::Result<W>`, qui écrit un CSV des commandes à travers un `BufWriter` et rend la sortie. Une erreur d'écriture, même au dernier vidage du tampon, doit être rendue à l'appelant.

## Les tests à faire passer

Ils sont dans [`src/vi19_fichiers/ecrire.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi19_fichiers/ecrire.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::exporter;
    use std::io::{self, Write};

    #[test]
    fn dans_un_vecteur() {
        let v = exporter(Vec::new(), &[(1001, 3490), (1002, 890)]).unwrap();
        assert_eq!(
            String::from_utf8(v).unwrap(),
            "numero;montant_centimes\n1001;3490\n1002;890\n"
        );
    }

    /// Un disque qui accepte 16 octets, puis se dit plein.
    struct DisquePlein(usize);

    impl Write for DisquePlein {
        fn write(&mut self, octets: &[u8]) -> io::Result<usize> {
            if self.0 + octets.len() > 16 {
                return Err(io::Error::new(io::ErrorKind::StorageFull, "disque plein"));
            }
            self.0 += octets.len();
            Ok(octets.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn le_disque_plein_est_signale() {
        // Tout tient dans le tampon de `BufWriter` : l'erreur n'apparaît qu'au
        // vidage final, que `into_inner` rend au lieu de l'ignorer.
        let e = exporter(DisquePlein(0), &[(1001, 3490)])
            .err()
            .expect("une erreur");
        assert_eq!(e.kind(), io::ErrorKind::StorageFull);
    }
}
```

{{% details title="Un indice" %}}
`BufWriter::into_inner` vide le tampon et rend la sortie, ou une `IntoInnerError` dont `into_error()` donne l'erreur d'entrée-sortie.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::io::{self, BufWriter, Write};

/// Écrit l'export CSV des commandes et rend la sortie, une fois tout écrit.
/// Les erreurs du dernier vidage du tampon sont rendues, pas perdues.
pub fn exporter<W: Write>(sortie: W, commandes: &[(u32, u64)]) -> io::Result<W> {
    let mut tampon = BufWriter::new(sortie);
    writeln!(tampon, "numero;montant_centimes")?;
    for (numero, montant) in commandes {
        writeln!(tampon, "{numero};{montant}")?;
    }
    tampon.into_inner().map_err(|e| e.into_error())
}
```

Avec un tampon, les `writeln!` réussissent tant que le tampon a de la place : l'écriture réelle a lieu plus tard. Dans le second test, tout l'export tient dans le tampon de 8 Kio, et c'est le vidage final qui rencontre le disque plein. Si le `BufWriter` était simplement détruit à la fin de la fonction, son `drop` viderait le tampon et **ignorerait** l'erreur : l'export semblerait réussi, et le fichier serait tronqué. `into_inner` fait le vidage explicitement et rend l'erreur. Rendre `W` permet aussi à l'appelant de récupérer son `Vec<u8>` ou de synchroniser son fichier (`sync_all`).

Sortie du script [`demo.sh`](../lire/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi19_fichiers::ecrire::
   test vi19_fichiers::ecrire::tests::dans_un_vecteur ... ok
   test vi19_fichiers::ecrire::tests::le_disque_plein_est_signale ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
