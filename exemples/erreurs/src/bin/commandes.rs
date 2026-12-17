//! Cinq commandes, quatre façons d'échouer : l'appelant décide quoi faire de
//! chaque erreur.

use erreurs::{ErreurCommande, ErreurPaiement, catalogue, chaine, commander};

fn main() {
    let catalogue = catalogue();
    let essais = [
        ("FIL-10", "10", "4970-1234"),
        ("FIL-10", "dix", "4970-1234"),
        ("THE-99", "1", "4970-1234"),
        ("MOU-01", "2", "4970-1234"),
        ("CAF-03", "3", "4000-0000"),
        ("CAF-03", "3", "hors-ligne"),
    ];
    for (reference, quantite, carte) in essais {
        print!("   {reference} × {quantite:<4} → ");
        match commander(&catalogue, reference, quantite, carte) {
            Ok(recu) => println!(
                "accepté : {} × {}, {}",
                recu.quantite, recu.produit, recu.paiement
            ),
            // Le service est indisponible : on réessaiera plus tard.
            Err(e @ ErreurCommande::Paiement(ErreurPaiement::Injoignable)) => {
                println!("mise en attente ({})", chaine(&e))
            }
            Err(erreur) => println!("refusé : {}", chaine(&erreur)),
        }
    }
}
