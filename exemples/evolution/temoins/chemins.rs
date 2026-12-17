// Les chemins de `use` : depuis la racine de la crate en 2015, depuis le
// module courant ou une crate externe en 2018.
mod catalogue {
    pub struct Produit {
        pub nom: &'static str,
    }
}

mod stock {
    use catalogue::Produit;

    pub fn premier() -> Produit {
        Produit { nom: "Moulin à café" }
    }
}

fn main() {
    println!("{}", stock::premier().nom);
}
