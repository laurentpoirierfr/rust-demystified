//! VI.19.2 : exporter, et ne perdre aucune erreur d'écriture.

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
