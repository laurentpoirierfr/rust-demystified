//! La grille des frais de port, sur quelques colis.

use expressions::{Destination, euros, frais_de_port};

fn main() {
    let colis = [
        (Destination::France, 300, 1200),
        (Destination::France, 1500, 3490),
        (Destination::France, 3500, 6980),
        (Destination::UnionEuropeenne, 800, 2020),
        (Destination::UnionEuropeenne, 3200, 4490),
        (Destination::Monde, 1800, 3490),
        (Destination::Monde, 2500, 3490),
    ];
    for (destination, grammes, montant) in colis {
        let frais = match frais_de_port(destination, grammes, montant) {
            Some(0) => "offerts".to_string(),
            Some(f) => euros(f),
            None => "pas d'envoi".to_string(),
        };
        let livraison = if matches!(destination, Destination::France) {
            "48 h"
        } else {
            "5 jours"
        };
        println!(
            "   {:<16} {grammes:>5} g  {:>9}  →  {frais:<12} ({livraison})",
            format!("{destination:?}"),
            euros(montant)
        );
    }
}
