// La remontée vers un trait parent : &dyn Produit devient &dyn Debug.
use std::fmt::Debug;

trait Produit: Debug {
    fn prix(&self) -> u32;
}

#[derive(Debug)]
struct Moulin;

impl Produit for Moulin {
    fn prix(&self) -> u32 {
        3490
    }
}

fn journaliser(objet: &dyn Debug) {
    println!("journal : {:?}", objet);
}

fn main() {
    let p: &dyn Produit = &Moulin;
    println!("prix : {}", p.prix());
    journaliser(p);
}
