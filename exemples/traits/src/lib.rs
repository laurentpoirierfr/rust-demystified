//! Chapitre II.8 : les moyens de paiement de la boutique.

use std::fmt;

/// Un montant en centimes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Centimes(pub u32);

impl fmt::Display for Centimes {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // f.pad respecte la largeur demandée : {:>10}
        f.pad(&format!("{},{:02} €", self.0 / 100, self.0 % 100))
    }
}

/// Ce que tout moyen de paiement sait faire.
pub trait MoyenDePaiement {
    /// Le nom affiché au client.
    fn nom(&self) -> String;

    /// Les frais facturés par la boutique pour ce moyen : aucun par défaut.
    fn frais(&self, _montant: Centimes) -> Centimes {
        Centimes(0)
    }

    /// Paie au plus `montant`, et rend ce qui a été payé.
    fn payer(&mut self, montant: Centimes) -> Result<Centimes, String>;
}

/// Une carte bancaire, avec un plafond et une commission en pour mille.
pub struct Carte {
    pub numero: String,
    pub plafond: Centimes,
    pub commission_pour_mille: u32,
}

/// Un virement : 0,50 € de frais.
pub struct Virement {
    pub iban: String,
}

/// Un bon d'achat, avec un solde qui baisse.
pub struct BonAchat {
    pub code: String,
    pub solde: Centimes,
}

impl MoyenDePaiement for Carte {
    fn nom(&self) -> String {
        format!("carte …{}", &self.numero[self.numero.len() - 4..])
    }

    fn frais(&self, montant: Centimes) -> Centimes {
        Centimes(montant.0 * self.commission_pour_mille / 1000)
    }

    fn payer(&mut self, montant: Centimes) -> Result<Centimes, String> {
        if montant > self.plafond {
            return Err(format!("plafond de {} dépassé", self.plafond));
        }
        Ok(montant)
    }
}

impl MoyenDePaiement for Virement {
    fn nom(&self) -> String {
        format!("virement {}", &self.iban[..4])
    }

    fn frais(&self, _montant: Centimes) -> Centimes {
        Centimes(50)
    }

    fn payer(&mut self, montant: Centimes) -> Result<Centimes, String> {
        Ok(montant)
    }
}

impl MoyenDePaiement for BonAchat {
    fn nom(&self) -> String {
        format!("bon {} (solde {})", self.code, self.solde)
    }

    fn payer(&mut self, montant: Centimes) -> Result<Centimes, String> {
        if self.solde.0 == 0 {
            return Err("bon épuisé".to_string());
        }
        let paye = Centimes(montant.0.min(self.solde.0));
        self.solde = Centimes(self.solde.0 - paye.0);
        Ok(paye)
    }
}

/// Paie une commande avec plusieurs moyens, dans l'ordre : chacun paie ce
/// qu'il peut, le suivant paie le reste. Des types différents dans un même
/// vecteur : des objets traits, `Box<dyn MoyenDePaiement>`.
pub fn payer_avec(moyens: &mut [Box<dyn MoyenDePaiement>], total: Centimes) -> Vec<String> {
    let mut reste = total;
    let mut journal = Vec::new();
    for moyen in moyens.iter_mut() {
        if reste.0 == 0 {
            break;
        }
        let nom = moyen.nom();
        match moyen.payer(reste) {
            Ok(paye) => {
                reste = Centimes(reste.0 - paye.0);
                journal.push(format!("{nom} : {paye} payés, reste {reste}"));
            }
            Err(motif) => journal.push(format!("{nom} : refusé, {motif}")),
        }
    }
    journal
}

/// La même opération, générique : un seul type de moyen, connu à la
/// compilation.
pub fn total_frais<M: MoyenDePaiement>(moyens: &[M], montant: Centimes) -> u64 {
    moyens.iter().map(|m| m.frais(montant).0 as u64).sum()
}

/// La même opération, dynamique : des moyens de types quelconques.
pub fn total_frais_dyn(moyens: &[Box<dyn MoyenDePaiement>], montant: Centimes) -> u64 {
    moyens.iter().map(|m| m.frais(montant).0 as u64).sum()
}

/// La même opération, avec une énumération : un ensemble fermé de moyens.
pub enum Moyen {
    Carte(Carte),
    Virement(Virement),
    Bon(BonAchat),
}

impl Moyen {
    pub fn frais(&self, montant: Centimes) -> Centimes {
        match self {
            Moyen::Carte(c) => c.frais(montant),
            Moyen::Virement(v) => v.frais(montant),
            Moyen::Bon(b) => b.frais(montant),
        }
    }
}

pub fn total_frais_enum(moyens: &[Moyen], montant: Centimes) -> u64 {
    moyens.iter().map(|m| m.frais(montant).0 as u64).sum()
}
