//! L'état d'une commande : avec des booléens, puis avec une énumération.

use enumerations::{Centimes, Commande, CommandePlate, Ligne, TransitionRefusee};

/// Une étape appliquée à la commande.
type Etape = fn(&mut Commande) -> Result<(), TransitionRefusee>;

fn main() {
    println!("-- avec des booléens et des Option : tout se construit");
    let incoherente = CommandePlate {
        expediee: true,
        annulee: true,
        suivi: Some("COLIS-88".to_string()),
        ..Default::default()
    };
    println!(
        "   payée {} · expédiée {} · annulée {} · paiement {:?} · suivi {:?}",
        incoherente.payee,
        incoherente.expediee,
        incoherente.annulee,
        incoherente.paiement,
        incoherente.suivi
    );

    println!("-- avec une énumération : seules les transitions prévues");
    let mut commande = Commande::new(
        1042,
        vec![
            Ligne::new("Moulin", 1, Centimes(3490)),
            Ligne::new("Filtre", 10, Centimes(20)),
        ],
    );
    println!(
        "   commande {} : {} · {}",
        commande.numero,
        commande.etat.nom(),
        commande.total()
    );
    let etapes: [(&str, Etape); 4] = [
        ("expedier(\"COLIS-88\")", |c| c.expedier("COLIS-88")),
        ("payer(\"PAY-7731\")", |c| c.payer("PAY-7731")),
        ("expedier(\"COLIS-88\")", |c| c.expedier("COLIS-88")),
        ("annuler(\"client\")", |c| c.annuler("client")),
    ];
    for (nom, etape) in etapes {
        match etape(&mut commande) {
            Ok(()) => println!("   {nom:<22} → {:?}", commande.etat),
            Err(refus) => println!("   {nom:<22} → refusé : {refus}"),
        }
    }
}
