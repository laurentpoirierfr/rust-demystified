// Refusé : sérialiser un type qui n'implémente pas Serialize.
struct Commande {
    numero: u64,
}

fn main() {
    let c = Commande { numero: 1042 };
    println!("{}", serde_json::to_string(&c).unwrap());
}
