// Refusé : la boutique livre maintenant en Suisse, mais le match des frais
// de port n'a pas été mis à jour.
enum Destination {
    France,
    UnionEuropeenne,
    Suisse,
    Monde,
}

fn frais_de_port(destination: Destination) -> u32 {
    match destination {
        Destination::France => 490,
        Destination::UnionEuropeenne => 990,
        Destination::Monde => 1990,
    }
}

fn main() {
    println!("{}", frais_de_port(Destination::Suisse));
}
