//! Le filtrage par motif sur l'état d'une commande.

use enumerations::{Centimes, Commande, Etat, Ligne};

/// Le message envoyé au client : un match qui lie les données des variantes.
fn message(commande: &Commande) -> String {
    match &commande.etat {
        Etat::EnAttente => "en attente de paiement".to_string(),
        Etat::Payee { .. } => "payée, en préparation".to_string(),
        Etat::Expediee { suivi, .. } => format!("expédiée, suivi {suivi}"),
        Etat::Annulee { motif } if motif == "rupture" => {
            "annulée : produit en rupture, remboursée".to_string()
        }
        Etat::Annulee { motif } => format!("annulée ({motif})"),
    }
}

/// La remise selon le total : intervalles et liaison avec @.
fn remise(total: Centimes) -> String {
    match total.0 {
        0..5_000 => "aucune".to_string(),
        t @ 5_000..10_000 => format!("5 % ({})", Centimes(t * 5 / 100)),
        t => format!("10 % ({})", Centimes(t / 10)),
    }
}

/// La référence de paiement, si la commande en a une : let … else.
fn paiement(commande: &Commande) -> Option<&str> {
    let (Etat::Payee { paiement } | Etat::Expediee { paiement, .. }) = &commande.etat else {
        return None;
    };
    Some(paiement)
}

fn main() {
    let ligne = |p, q, c| Ligne::new(p, q, Centimes(c));
    let mut commandes = vec![
        Commande::new(1042, vec![ligne("Moulin", 1, 3490)]),
        Commande::new(1043, vec![ligne("Café en grains", 6, 1010)]),
        Commande::new(
            1044,
            vec![ligne("Théière", 2, 2450), ligne("Tasse", 8, 790)],
        ),
        Commande::new(1045, vec![ligne("Filtre", 10, 20)]),
        Commande::new(1046, vec![ligne("Thé vert", 1, 650)]),
    ];
    commandes[1].payer("PAY-1043").unwrap();
    commandes[2].payer("PAY-1044").unwrap();
    commandes[2].expedier("COLIS-1044").unwrap();
    commandes[3].annuler("rupture").unwrap();
    commandes[4].annuler("client").unwrap();

    for c in &commandes {
        println!(
            "   {} · {:>9} · remise {:<16} · paiement {:<10} · {}",
            c.numero,
            c.total().to_string(),
            remise(c.total()),
            paiement(c).unwrap_or("—"),
            message(c)
        );
    }

    // if let : un seul cas intéresse.
    let a_expedier = commandes
        .iter()
        .filter(|c| matches!(c.etat, Etat::Payee { .. }))
        .count();
    if let Some(c) = commandes
        .iter()
        .find(|c| matches!(c.etat, Etat::Expediee { .. }))
    {
        println!(
            "-- première commande expédiée : {}, {} à expédier",
            c.numero, a_expedier
        );
    }
}
