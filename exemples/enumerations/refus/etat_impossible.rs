// Refusé : une commande expédiée sans référence de paiement.
enum Etat {
    EnAttente,
    Payee { paiement: String },
    Expediee { paiement: String, suivi: String },
}

fn main() {
    let etat = Etat::Expediee { suivi: "COLIS-88".to_string() };
    if let Etat::Expediee { suivi, .. } = etat {
        println!("{suivi}");
    }
}
