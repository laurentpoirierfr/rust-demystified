// VI.20.1, le code de départ : l'heure d'ouverture vient de l'horloge murale.
use std::time::{Instant, SystemTime};

fn main() {
    let ouvert_le = SystemTime::now();
    let ecoule = Instant::now() - ouvert_le;
    println!("{ecoule:?}");
}
