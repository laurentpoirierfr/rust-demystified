// Refusé : le compilateur ne peut pas deviner en quel type lire la quantité.
fn main() {
    let quantite = "3".parse().unwrap();
    println!("quantité : {quantite}");
}
