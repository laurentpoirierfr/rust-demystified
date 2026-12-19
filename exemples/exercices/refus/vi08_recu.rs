// VI.8.2, le code de départ : une méthode générique dans le trait.
use std::io::{self, Write};

trait Recu {
    fn ecrire<W: Write>(&self, total_centimes: u64, sortie: W) -> io::Result<()>;
}

struct Texte;

impl Recu for Texte {
    fn ecrire<W: Write>(&self, total_centimes: u64, mut sortie: W) -> io::Result<()> {
        writeln!(sortie, "Total : {total_centimes}")
    }
}

fn main() {
    let format: Box<dyn Recu> = Box::new(Texte);
    format.ecrire(10470, io::stdout()).unwrap();
}
