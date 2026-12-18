//! Un constructeur et une commande dont l'état est dans le type.

use idiomatique::etats::{Livraison, nouvelle};
use idiomatique::types::{Centimes, Reference};

fn main() {
    let r = |t: &str| Reference::try_from(t).unwrap();
    let panier = nouvelle(1042)
        .ajouter(r("CAF-0042"), Centimes::new(3490), 1)
        .ajouter(r("FIL-0007"), Centimes::new(200), 10);
    println!(
        "-- {} : total {}",
        std::any::type_name_of_val(&panier),
        panier.total()
    );
    let payee = panier.payer();
    println!("-- {}", std::any::type_name_of_val(&payee));
    let expediee = payee.expedier("Colissimo");
    println!(
        "-- {} : {}",
        std::any::type_name_of_val(&expediee),
        expediee.suivi()
    );
    println!(
        "   taille de Commande<Panier> = Commande<Expediee> : {} octets",
        std::mem::size_of_val(&expediee)
    );

    println!("-- le constructeur de la livraison");
    let essais = [
        Livraison::default()
            .adresse("12 rue des Lilas, Lyon")
            .express()
            .creneau(9, 12)
            .construire(),
        Livraison::default()
            .adresse("3 place du Marché, Nantes")
            .instructions("code 4512")
            .construire(),
        Livraison::default().express().construire(),
        Livraison::default()
            .adresse("Paris")
            .creneau(18, 9)
            .construire(),
    ];
    for e in essais {
        println!("   {e:?}");
    }
}
