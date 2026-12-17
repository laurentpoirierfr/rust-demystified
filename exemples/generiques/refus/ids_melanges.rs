// Refusé : chercher un client avec l'identifiant d'un produit.
use std::marker::PhantomData;

struct Id<T> {
    valeur: u32,
    type_: PhantomData<T>,
}
struct Produit;
struct Client;

fn trouver_client(id: Id<Client>) -> u32 {
    id.valeur
}

fn main() {
    let moulin: Id<Produit> = Id { valeur: 1, type_: PhantomData };
    println!("{}", trouver_client(moulin));
}
