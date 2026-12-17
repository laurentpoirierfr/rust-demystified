//! Chapitre II.6 : la commande et ses états.

use std::fmt;
use std::ops::{Add, Mul};

/// Un montant en centimes. Un type à part : il ne se confond pas avec une
/// quantité, même si les deux sont des `u32`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct Centimes(pub u32);

impl Add for Centimes {
    type Output = Centimes;
    fn add(self, autre: Centimes) -> Centimes {
        Centimes(self.0 + autre.0)
    }
}

/// Un prix unitaire multiplié par une quantité.
impl Mul<u32> for Centimes {
    type Output = Centimes;
    fn mul(self, quantite: u32) -> Centimes {
        Centimes(self.0 * quantite)
    }
}

impl fmt::Display for Centimes {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{},{:02} €", self.0 / 100, self.0 % 100)
    }
}

/// Une ligne de commande.
#[derive(Debug, Clone)]
pub struct Ligne {
    pub produit: String,
    pub quantite: u32,
    pub prix: Centimes,
}

impl Ligne {
    pub fn new(produit: &str, quantite: u32, prix: Centimes) -> Ligne {
        Ligne {
            produit: produit.to_string(),
            quantite,
            prix,
        }
    }

    pub fn montant(&self) -> Centimes {
        self.prix * self.quantite
    }
}

/// L'état d'une commande. Chaque état porte les données qui n'ont de sens
/// que dans cet état : une référence de paiement n'existe qu'une fois payé.
#[derive(Debug, Clone, PartialEq)]
pub enum Etat {
    EnAttente,
    Payee { paiement: String },
    Expediee { paiement: String, suivi: String },
    Annulee { motif: String },
}

/// Une commande : ses lignes, et son état.
#[derive(Debug, Clone)]
pub struct Commande {
    pub numero: u32,
    pub lignes: Vec<Ligne>,
    pub etat: Etat,
}

/// Une transition refusée.
#[derive(Debug, PartialEq)]
pub struct TransitionRefusee {
    pub depuis: &'static str,
    pub vers: &'static str,
}

impl fmt::Display for TransitionRefusee {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "impossible de passer de « {} » à « {} »",
            self.depuis, self.vers
        )
    }
}

impl Etat {
    pub fn nom(&self) -> &'static str {
        match self {
            Etat::EnAttente => "en attente",
            Etat::Payee { .. } => "payée",
            Etat::Expediee { .. } => "expédiée",
            Etat::Annulee { .. } => "annulée",
        }
    }
}

impl Commande {
    pub fn new(numero: u32, lignes: Vec<Ligne>) -> Commande {
        Commande {
            numero,
            lignes,
            etat: Etat::EnAttente,
        }
    }

    pub fn total(&self) -> Centimes {
        self.lignes
            .iter()
            .map(Ligne::montant)
            .fold(Centimes(0), |a, b| a + b)
    }

    /// Enregistre le paiement : seulement depuis « en attente ».
    pub fn payer(&mut self, paiement: &str) -> Result<(), TransitionRefusee> {
        match self.etat {
            Etat::EnAttente => {
                self.etat = Etat::Payee {
                    paiement: paiement.to_string(),
                };
                Ok(())
            }
            ref autre => Err(TransitionRefusee {
                depuis: autre.nom(),
                vers: "payée",
            }),
        }
    }

    /// Expédie : seulement une commande payée, dont on garde le paiement.
    pub fn expedier(&mut self, suivi: &str) -> Result<(), TransitionRefusee> {
        // mem::replace met provisoirement EnAttente à la place de l'état, et
        // rend l'ancien par valeur : sa référence de paiement est déplacée
        // dans le nouvel état, sans copie.
        match std::mem::replace(&mut self.etat, Etat::EnAttente) {
            Etat::Payee { paiement } => {
                self.etat = Etat::Expediee {
                    paiement,
                    suivi: suivi.to_string(),
                };
                Ok(())
            }
            autre => {
                let refus = TransitionRefusee {
                    depuis: autre.nom(),
                    vers: "expédiée",
                };
                self.etat = autre;
                Err(refus)
            }
        }
    }

    /// Annule : pas une commande déjà expédiée.
    pub fn annuler(&mut self, motif: &str) -> Result<(), TransitionRefusee> {
        match self.etat {
            Etat::Expediee { .. } | Etat::Annulee { .. } => Err(TransitionRefusee {
                depuis: self.etat.nom(),
                vers: "annulée",
            }),
            Etat::EnAttente | Etat::Payee { .. } => {
                self.etat = Etat::Annulee {
                    motif: motif.to_string(),
                };
                Ok(())
            }
        }
    }
}

/// La même commande, modélisée sans énumération : des booléens et des champs
/// optionnels, comme on l'écrirait souvent en Go ou en Java.
#[derive(Debug, Default)]
pub struct CommandePlate {
    pub payee: bool,
    pub expediee: bool,
    pub annulee: bool,
    pub paiement: Option<String>,
    pub suivi: Option<String>,
    pub motif: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_normal() {
        let mut c = Commande::new(1, vec![Ligne::new("Moulin", 1, Centimes(3490))]);
        assert_eq!(c.payer("PAY-1"), Ok(()));
        assert_eq!(c.expedier("COLIS-1"), Ok(()));
        assert_eq!(
            c.etat,
            Etat::Expediee {
                paiement: "PAY-1".into(),
                suivi: "COLIS-1".into()
            }
        );
    }

    #[test]
    fn expedier_sans_payer_ne_change_rien() {
        let mut c = Commande::new(1, vec![]);
        assert!(c.expedier("COLIS-1").is_err());
        assert_eq!(c.etat, Etat::EnAttente);
    }
}
