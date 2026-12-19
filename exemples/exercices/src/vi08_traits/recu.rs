//! VI.8.2 : exporter un reçu, vers n'importe quelle sortie, derrière `dyn`.

use std::io::{self, Write};

/// Un format de reçu, choisi à l'exécution.
pub trait Recu {
    fn ecrire(&self, total_centimes: u64, sortie: &mut dyn Write) -> io::Result<()>;
}

pub struct Texte;
pub struct Csv;

impl Recu for Texte {
    fn ecrire(&self, total_centimes: u64, sortie: &mut dyn Write) -> io::Result<()> {
        writeln!(
            sortie,
            "Total : {},{:02} €",
            total_centimes / 100,
            total_centimes % 100
        )
    }
}

impl Recu for Csv {
    fn ecrire(&self, total_centimes: u64, sortie: &mut dyn Write) -> io::Result<()> {
        writeln!(sortie, "total_centimes\n{total_centimes}")
    }
}

/// Le format demandé par le client, ou `None`.
pub fn format_recu(nom: &str) -> Option<Box<dyn Recu>> {
    match nom {
        "texte" => Some(Box::new(Texte)),
        "csv" => Some(Box::new(Csv)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_format_choisi_a_l_execution() {
        let mut tampon = Vec::new();
        for nom in ["texte", "csv"] {
            format_recu(nom)
                .expect("format connu")
                .ecrire(10470, &mut tampon)
                .unwrap();
        }
        assert_eq!(
            String::from_utf8(tampon).unwrap(),
            "Total : 104,70 €\ntotal_centimes\n10470\n"
        );
        assert!(format_recu("pdf").is_none());
    }
}
