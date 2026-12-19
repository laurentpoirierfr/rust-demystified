// VI.5.2, le code de départ.
fn description(fiche: &str, fournisseur: &str) -> &str {
    if fiche.trim().is_empty() { fournisseur } else { fiche }
}

fn main() {
    println!("{}", description("", "Moulin manuel"));
}
