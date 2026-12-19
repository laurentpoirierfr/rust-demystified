// VI.9.3, le code de départ : un client passé à la place d'un produit.
use std::marker::PhantomData;

struct Produit;
struct Client;

struct Id<T> {
    valeur: u32,
    _entite: PhantomData<T>,
}

fn id<T>(valeur: u32) -> Id<T> {
    Id { valeur, _entite: PhantomData }
}

fn commander(client: Id<Client>, produit: Id<Produit>) -> u32 {
    client.valeur * 1000 + produit.valeur
}

fn main() {
    let client: Id<Client> = id(7);
    let produit: Id<Produit> = id(42);
    println!("{}", commander(produit, client));
}
