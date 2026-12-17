// Refusé : deux emprunts exclusifs du même panier en même temps.
fn main() {
    let mut panier: Vec<String> = Vec::new();
    let client = &mut panier;
    let promotion = &mut panier;
    client.push("Moulin".to_string());
    promotion.push("Filtre offert".to_string());
    println!("{}", panier.len());
}
