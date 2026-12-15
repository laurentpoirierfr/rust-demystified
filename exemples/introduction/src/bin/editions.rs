//! Un paquet de l'édition 2024 appelle une bibliothèque de l'édition 2015.
//! `async` y est un mot-clé : l'identifiant brut `r#async` désigne la
//! fonction de la bibliothèque.

fn main() {
    println!("{}", ancienne::r#async(1042));
}
