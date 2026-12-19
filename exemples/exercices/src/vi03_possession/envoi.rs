//! VI.3.1 : envoyer la confirmation, puis archiver la commande.

/// Une commande, avec sa référence et l'adresse du client.
#[derive(Debug, PartialEq)]
pub struct Commande {
    pub numero: u32,
    pub email: String,
}

/// Le texte de l'e-mail de confirmation : il lit la commande, sans la prendre.
pub fn confirmation(commande: &Commande) -> String {
    format!(
        "À {} : commande {} confirmée",
        commande.email, commande.numero
    )
}

/// Range la commande dans l'archive, qui en devient propriétaire.
pub fn archiver(commande: Commande, archive: &mut Vec<Commande>) {
    archive.push(commande);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confirmer_puis_archiver() {
        let commande = Commande {
            numero: 42,
            email: "ana@exemple.fr".into(),
        };
        let mut archive = Vec::new();
        let texte = confirmation(&commande);
        archiver(commande, &mut archive);
        assert_eq!(texte, "À ana@exemple.fr : commande 42 confirmée");
        assert_eq!(archive[0].numero, 42);
    }
}
