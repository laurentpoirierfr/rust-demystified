//! Le paiement réessayé : `loop` rend la référence du paiement accepté.

/// Un service de paiement simulé : les réponses sont écrites d'avance, pour
/// une démonstration identique à chaque exécution.
struct ServiceDePaiement {
    reponses: Vec<Result<&'static str, &'static str>>,
}

impl ServiceDePaiement {
    fn payer(&mut self, _centimes: u32) -> Result<&'static str, &'static str> {
        self.reponses.remove(0)
    }
}

fn payer_avec_essais(service: &mut ServiceDePaiement, centimes: u32) -> Option<&'static str> {
    let mut essai = 0;
    let reference = loop {
        essai += 1;
        match service.payer(centimes) {
            Ok(reference) => break reference,
            Err(erreur) if essai < 3 => println!("   essai {essai} : {erreur}, nouvel essai"),
            Err(erreur) => {
                println!("   essai {essai} : {erreur}, abandon");
                return None;
            }
        }
    };
    println!("   essai {essai} : accepté");
    Some(reference)
}

fn main() {
    let mut service = ServiceDePaiement {
        reponses: vec![Err("délai dépassé"), Err("délai dépassé"), Ok("PAY-7731")],
    };
    println!("-- commande 1042");
    println!("   référence : {:?}", payer_avec_essais(&mut service, 3490));

    let mut service = ServiceDePaiement {
        reponses: vec![
            Err("délai dépassé"),
            Err("service indisponible"),
            Err("délai dépassé"),
        ],
    };
    println!("-- commande 1043");
    println!("   référence : {:?}", payer_avec_essais(&mut service, 1200));
}
