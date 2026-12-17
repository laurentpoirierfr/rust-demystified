// Refusé : la boutique ajoute l'état Remboursee, mais le message au client
// n'a pas été mis à jour.
enum Etat {
    EnAttente,
    Payee { paiement: String },
    Expediee { paiement: String, suivi: String },
    Annulee { motif: String },
    Remboursee { montant: u32 },
}

fn message(etat: &Etat) -> String {
    match etat {
        Etat::EnAttente => "en attente de paiement".to_string(),
        Etat::Payee { .. } => "payée, en préparation".to_string(),
        Etat::Expediee { suivi, .. } => format!("expédiée, suivi {suivi}"),
        Etat::Annulee { motif } => format!("annulée ({motif})"),
    }
}

fn main() {
    println!("{}", message(&Etat::Remboursee { montant: 3490 }));
}
