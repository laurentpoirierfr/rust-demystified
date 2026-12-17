// L'opérateur ? : refusé par Rust 1.12, accepté par Rust 1.13.
use std::fs::File;
use std::io::{self, Read};

fn lire(chemin: &str) -> Result<String, io::Error> {
    let mut texte = String::new();
    File::open(chemin)?.read_to_string(&mut texte)?;
    Ok(texte)
}

fn main() {
    match lire("temoins/stock.rs") {
        Ok(t) => println!("{} octets lus", t.len()),
        Err(e) => println!("erreur : {}", e),
    }
}
