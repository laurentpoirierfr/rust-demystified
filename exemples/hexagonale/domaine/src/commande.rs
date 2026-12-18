//! Le cas d'usage « passer une commande ».

use crate::ports::{Catalogue, Commandes, ErreurInfra, Notifications};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ligne {
    pub reference: String,
    pub quantite: u32,
    pub prix_centimes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commande {
    pub numero: Option<u64>,
    pub client: String,
    pub lignes: Vec<Ligne>,
}

impl Commande {
    pub fn total_centimes(&self) -> u64 {
        self.lignes
            .iter()
            .map(|l| l.prix_centimes * l.quantite as u64)
            .sum()
    }
}

/// Ce qui peut empêcher une commande : des règles du domaine, ou une panne.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErreurCommande {
    Vide,
    QuantiteNulle(String),
    ProduitInconnu(String),
    StockInsuffisant {
        reference: String,
        demande: u32,
        disponible: u32,
    },
    Infrastructure(ErreurInfra),
}

impl From<ErreurInfra> for ErreurCommande {
    fn from(e: ErreurInfra) -> Self {
        ErreurCommande::Infrastructure(e)
    }
}

/// Le cas d'usage, générique sur ses ports : il ne sait pas ce qu'il y a derrière.
pub struct PasserCommande<C, R, N> {
    pub catalogue: C,
    pub commandes: R,
    pub notifications: N,
}

impl<C: Catalogue, R: Commandes, N: Notifications> PasserCommande<C, R, N> {
    pub async fn executer(
        &self,
        client: &str,
        demandes: &[(&str, u32)],
    ) -> Result<Commande, ErreurCommande> {
        if demandes.is_empty() {
            return Err(ErreurCommande::Vide);
        }
        let mut lignes = Vec::new();
        for &(reference, quantite) in demandes {
            if quantite == 0 {
                return Err(ErreurCommande::QuantiteNulle(reference.to_string()));
            }
            let (prix, _) = self
                .catalogue
                .prix_et_stock(reference)
                .await?
                .ok_or_else(|| ErreurCommande::ProduitInconnu(reference.to_string()))?;
            lignes.push(Ligne {
                reference: reference.to_string(),
                quantite,
                prix_centimes: prix,
            });
        }
        // Réserver ligne par ligne ; si l'une échoue, rendre les précédentes.
        for (i, ligne) in lignes.iter().enumerate() {
            if !self
                .catalogue
                .reserver(&ligne.reference, ligne.quantite)
                .await?
            {
                for prec in &lignes[..i] {
                    self.catalogue
                        .liberer(&prec.reference, prec.quantite)
                        .await?;
                }
                let disponible = self
                    .catalogue
                    .prix_et_stock(&ligne.reference)
                    .await?
                    .map_or(0, |(_, s)| s);
                return Err(ErreurCommande::StockInsuffisant {
                    reference: ligne.reference.clone(),
                    demande: ligne.quantite,
                    disponible,
                });
            }
        }
        let mut commande = Commande {
            numero: None,
            client: client.to_string(),
            lignes,
        };
        let numero = self.commandes.enregistrer(&commande).await?;
        commande.numero = Some(numero);
        self.notifications
            .confirmer(client, numero, commande.total_centimes())
            .await?;
        Ok(commande)
    }
}
