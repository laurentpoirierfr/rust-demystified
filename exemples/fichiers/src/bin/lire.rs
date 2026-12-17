//! Lire un catalogue d'un million de lignes, de trois façons :
//!
//!     lire <fichier> tout | lines | read_line

use fichiers::{analyser, memoire_max_kio};
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let chemin = args.next().expect("fichier");
    let mode = args.next().unwrap_or_default();
    let debut = Instant::now();
    let total: u64 = match mode.as_str() {
        "tout" => {
            let texte = fs::read_to_string(&chemin).unwrap();
            texte
                .lines()
                .skip(1)
                .map(|l| analyser(l).unwrap().centimes as u64)
                .sum()
        }
        "lines" => BufReader::new(File::open(&chemin).unwrap())
            .lines()
            .skip(1)
            .map(|l| analyser(&l.unwrap()).unwrap().centimes as u64)
            .sum(),
        _ => {
            let mut lecteur = BufReader::new(File::open(&chemin).unwrap());
            let mut tampon = String::new();
            let mut total = 0;
            lecteur.read_line(&mut tampon).unwrap(); // en-tête
            loop {
                tampon.clear();
                if lecteur.read_line(&mut tampon).unwrap() == 0 {
                    break;
                }
                total += analyser(tampon.trim_end()).unwrap().centimes as u64;
            }
            total
        }
    };
    println!(
        "   {mode:<10} total {total} · {:>4} ms · mémoire max {:>6} Kio",
        debut.elapsed().as_millis(),
        memoire_max_kio()
    );
}
