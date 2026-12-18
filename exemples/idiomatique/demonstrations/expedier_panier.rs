// Refusé : on n'expédie pas une commande qui n'est pas payée.
use idiomatique::etats::nouvelle;

fn main() {
    let panier = nouvelle(1042);
    let _ = panier.expedier("Colissimo");
}
