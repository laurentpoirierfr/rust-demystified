//! VI.6.2 : l'état d'une commande, et ses transitions.

/// Chaque état porte les données qui n'existent que dans cet état.
#[derive(Debug, PartialEq)]
pub enum Etat {
    EnAttente,
    Payee { montant_centimes: u64 },
    Expediee { suivi: String },
    Livree,
    Annulee { raison: String },
}

impl Etat {
    /// Seule une commande payée s'expédie ; sinon l'état est rendu intact.
    pub fn expedier(self, suivi: &str) -> Result<Etat, Etat> {
        match self {
            Etat::Payee { .. } => Ok(Etat::Expediee {
                suivi: suivi.to_string(),
            }),
            autre => Err(autre),
        }
    }

    /// Une commande s'annule tant qu'elle n'est pas partie.
    pub fn peut_annuler(&self) -> bool {
        matches!(self, Etat::EnAttente | Etat::Payee { .. })
    }

    /// Le numéro de suivi, s'il existe dans cet état.
    pub fn suivi(&self) -> Option<&str> {
        if let Etat::Expediee { suivi } = self {
            Some(suivi)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Etat;

    #[test]
    fn payee_puis_expediee() {
        let etat = Etat::Payee {
            montant_centimes: 3490,
        }
        .expedier("LP123FR")
        .expect("payée");
        assert_eq!(etat.suivi(), Some("LP123FR"));
        assert!(!etat.peut_annuler());
    }

    #[test]
    fn on_n_expedie_pas_une_commande_impayee() {
        assert_eq!(Etat::EnAttente.expedier("LP123FR"), Err(Etat::EnAttente));
        let annulee = Etat::Annulee {
            raison: "rupture".into(),
        };
        assert!(annulee.expedier("LP123FR").is_err());
    }

    #[test]
    fn annulation() {
        assert!(Etat::EnAttente.peut_annuler());
        assert!(
            Etat::Payee {
                montant_centimes: 1
            }
            .peut_annuler()
        );
        assert!(!Etat::Livree.peut_annuler());
    }
}
