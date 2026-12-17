// Refusé : un dépôt de f64. f64 n'implémente pas Entite.
trait Entite {
    fn id(&self) -> u32;
}

struct Depot<T: Entite> {
    elements: Vec<T>,
}

fn main() {
    let depot: Depot<f64> = Depot { elements: vec![] };
    println!("{}", depot.elements.len());
}
