// Refusé par la macro elle-même : Fiche ne s'applique pas à une énumération.
use boutique_derive::Fiche;

#[derive(Fiche)]
enum Statut {
    Payee,
    Expediee,
}

fn main() {}
