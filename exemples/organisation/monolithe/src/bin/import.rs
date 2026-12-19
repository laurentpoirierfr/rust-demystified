//! Un second programme de la même crate : vérifie un fichier de références.
//!   cargo run --bin import -- CAF-0042 caf-42

use boutique::Reference;

fn main() {
    for texte in std::env::args().skip(1) {
        match Reference::try_from(texte.as_str()) {
            Ok(r) => println!("{} : valide", r.as_str()),
            Err(e) => println!("{} : invalide", e.0),
        }
    }
}
