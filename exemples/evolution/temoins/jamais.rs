// Le type `!` : une erreur qui ne peut pas arriver.
use std::str::FromStr;

#[derive(Debug)]
struct Reference(String);

/// Toute chaîne est une référence acceptable : la conversion ne peut pas échouer.
impl FromStr for Reference {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        Ok(Reference(s.trim().to_uppercase()))
    }
}

fn main() {
    // Le motif est irréfutable : l'erreur de type `!` n'a aucune valeur.
    let Ok(r) = "caf-0042 ".parse::<Reference>();
    println!("{:?} : {}", r, r.0.len());
}
