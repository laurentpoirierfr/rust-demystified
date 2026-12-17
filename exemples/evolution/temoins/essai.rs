// La macro try!, avant l'opérateur ?.
use std::fs::File;
use std::io::{self, Read};

fn lire(chemin: &str) -> Result<String, io::Error> {
    let mut texte = String::new();
    try!(try!(File::open(chemin)).read_to_string(&mut texte));
    Ok(texte)
}

fn main() {
    match lire("/etc/inexistant") {
        Ok(t) => println!("{} octets lus", t.len()),
        Err(e) => println!("erreur : {}", e),
    }
}
