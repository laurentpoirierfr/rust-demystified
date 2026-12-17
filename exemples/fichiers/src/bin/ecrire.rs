//! Écrire 1 000 000 de lignes : directement dans le fichier, ou à travers
//! un BufWriter.
//!
//!     ecrire <fichier> direct | tampon

use std::fs::File;
use std::io::{BufWriter, Write};
use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let chemin = args.next().expect("fichier");
    let mode = args.next().unwrap_or_default();
    let debut = Instant::now();
    let fichier = File::create(&chemin).unwrap();
    if mode == "direct" {
        let mut sortie = fichier;
        for i in 0..1_000_000 {
            writeln!(sortie, "REF-{i:07};Produit n°{i};{}", 100 + i * 7 % 9900).unwrap();
        }
    } else {
        let mut sortie = BufWriter::new(fichier);
        for i in 0..1_000_000 {
            writeln!(sortie, "REF-{i:07};Produit n°{i};{}", 100 + i * 7 % 9900).unwrap();
        }
        sortie.flush().unwrap();
    }
    let taille = std::fs::metadata(&chemin).unwrap().len();
    println!(
        "   {mode:<7} {taille} octets · {:>5} ms",
        debut.elapsed().as_millis()
    );
}
