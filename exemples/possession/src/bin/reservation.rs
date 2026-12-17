//! Drop : la réservation de stock se libère d'elle-même, à la fin de sa
//! portée, dans l'ordre inverse de création.

use possession::Reservation;

fn preparer(commande: u32, reservations: Vec<Reservation>) {
    println!(
        "   commande {commande} : {} réservations prises en charge",
        reservations.len()
    );
} // `reservations` est libéré ici, avec tout son contenu

fn main() {
    println!("-- un bloc");
    {
        let _moulin = Reservation::new("Moulin", 1);
        let _filtres = Reservation::new("Filtre", 10);
        println!("   … paiement en cours");
    }
    println!("-- fin du bloc passée");

    println!("-- drop() explicite : le paiement a échoué");
    let tasse = Reservation::new("Tasse", 2);
    drop(tasse);
    println!("   (la suite ne garde pas la tasse)");

    println!("-- déplacée dans une fonction");
    let lot = vec![
        Reservation::new("Thé vert", 3),
        Reservation::new("Théière", 1),
    ];
    preparer(1042, lot);
    println!("-- retour dans main");

    println!("-- une panique");
    let resultat = std::panic::catch_unwind(|| {
        let _r = Reservation::new("Café moulu", 5);
        panic!("service de paiement injoignable");
    });
    println!("   panique rattrapée : {}", resultat.is_err());
}
