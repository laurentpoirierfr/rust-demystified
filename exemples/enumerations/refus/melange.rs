// Refusé : la quantité et le prix sont inversés à l'appel. Avec deux u32, le
// compilateur ne verrait rien ; avec un type Centimes, il refuse.
struct Centimes(u32);

fn montant(quantite: u32, prix: Centimes) -> Centimes {
    Centimes(quantite * prix.0)
}

fn main() {
    let prix = Centimes(3490);
    let quantite = 2;
    let total = montant(prix, quantite);
    println!("{}", total.0);
}
