//! VI.25.3 : tester l'envoi des e-mails, sans en envoyer.

use std::cell::RefCell;

/// Ce dont la confirmation a besoin pour prévenir le client.
pub trait Messagerie {
    fn envoyer(&self, destinataire: &str, sujet: &str) -> Result<(), String>;
}

/// Confirme une commande payée : un e-mail au client. Rend le nombre d'e-mails envoyés.
pub fn confirmer(
    commandes: &[(u32, &str, bool)],
    messagerie: &dyn Messagerie,
) -> Result<u32, String> {
    let mut envoyes = 0;
    for &(numero, email, payee) in commandes {
        if payee {
            messagerie.envoyer(email, &format!("Commande {numero} confirmée"))?;
            envoyes += 1;
        }
    }
    Ok(envoyes)
}

/// La doublure des tests : elle note ce qu'on lui demande, et peut échouer.
#[derive(Default)]
pub struct MessagerieDeTest {
    pub envois: RefCell<Vec<(String, String)>>,
    pub panne_apres: Option<usize>,
}

impl Messagerie for MessagerieDeTest {
    fn envoyer(&self, destinataire: &str, sujet: &str) -> Result<(), String> {
        let mut envois = self.envois.borrow_mut();
        if self.panne_apres.is_some_and(|n| envois.len() >= n) {
            return Err("serveur SMTP indisponible".into());
        }
        envois.push((destinataire.into(), sujet.into()));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMMANDES: [(u32, &str, bool); 3] = [
        (1041, "ana@exemple.fr", true),
        (1042, "ben@exemple.fr", false),
        (1043, "chloe@exemple.fr", true),
    ];

    #[test]
    fn un_e_mail_par_commande_payee() {
        let messagerie = MessagerieDeTest::default();
        assert_eq!(confirmer(&COMMANDES, &messagerie), Ok(2));
        let envois = messagerie.envois.borrow();
        assert_eq!(
            envois[1],
            (
                "chloe@exemple.fr".to_string(),
                "Commande 1043 confirmée".to_string()
            )
        );
    }

    #[test]
    fn la_panne_est_remontee() {
        let messagerie = MessagerieDeTest {
            panne_apres: Some(1),
            ..Default::default()
        };
        assert_eq!(
            confirmer(&COMMANDES, &messagerie),
            Err("serveur SMTP indisponible".into())
        );
        assert_eq!(messagerie.envois.borrow().len(), 1);
    }
}
