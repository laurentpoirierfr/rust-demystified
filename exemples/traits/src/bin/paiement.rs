//! Payer une commande de 87,40 € avec un bon d'achat, une carte plafonnée,
//! puis un virement.

use traits::{BonAchat, Carte, Centimes, MoyenDePaiement, Virement, payer_avec};

fn main() {
    let mut moyens: Vec<Box<dyn MoyenDePaiement>> = vec![
        Box::new(BonAchat {
            code: "NOEL25".into(),
            solde: Centimes(2500),
        }),
        Box::new(Carte {
            numero: "4970123412341234".into(),
            plafond: Centimes(5000),
            commission_pour_mille: 10,
        }),
        Box::new(Virement {
            iban: "FR7630006000011234567890189".into(),
        }),
    ];
    let total = Centimes(8740);
    println!("-- commande de {total}, trois moyens");
    for ligne in payer_avec(&mut moyens, total) {
        println!("   {ligne}");
    }
    println!("-- frais facturés");
    for m in &moyens {
        println!("   {:<28} {}", m.nom(), m.frais(total));
    }
    println!(
        "-- tailles : &Carte {} octets, &dyn MoyenDePaiement {} octets, Box<dyn MoyenDePaiement> {} octets",
        size_of::<&Carte>(),
        size_of::<&dyn MoyenDePaiement>(),
        size_of::<Box<dyn MoyenDePaiement>>()
    );
}
