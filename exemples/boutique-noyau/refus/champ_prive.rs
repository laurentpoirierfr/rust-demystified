// Refusé : le champ prix est privé au module catalogue.
mod catalogue {
    pub struct Produit {
        pub nom: String,
        prix: u32,
    }

    impl Produit {
        pub fn new(nom: &str, prix: u32) -> Self {
            Produit { nom: nom.to_string(), prix }
        }
    }
}

fn main() {
    let mut moulin = catalogue::Produit::new("Moulin", 3490);
    moulin.prix = 0;
    println!("{}", moulin.nom);
}
