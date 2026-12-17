// Une crate de 2015, à migrer vers l'édition 2018 avec cargo fix --edition.
use std::num::ParseIntError;

mod catalogue {
    pub struct Produit {
        pub nom: &'static str,
        pub prix: u32,
    }
}

mod stock {
    use catalogue::Produit;

    pub fn premier() -> Produit {
        Produit { nom: "Moulin à café", prix: 3490 }
    }
}

trait Remise {
    fn appliquer(&self, u32) -> u32;
}

struct Soldes;

impl Remise for Soldes {
    fn appliquer(&self, prix: u32) -> u32 {
        prix * 80 / 100
    }
}

fn quantite(saisie: &str) -> Result<u32, ParseIntError> {
    let async = try!(saisie.parse::<u32>());
    Ok(async)
}

fn main() {
    let p = stock::premier();
    let remise: Box<Remise> = Box::new(Soldes);
    println!("{} : {} → {}", p.nom, p.prix, remise.appliquer(p.prix));
    println!("{:?}", quantite("3"));
}
