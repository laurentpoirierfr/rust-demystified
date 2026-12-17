// Refusé : les deux branches d'un if qui rend une valeur doivent avoir le
// même type.
fn main() {
    let montant = 3490;
    let frais = if montant >= 5000 { 0 } else { "4,90 €" };
    println!("{frais}");
}
