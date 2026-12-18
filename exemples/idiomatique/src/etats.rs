//! Un constructeur pour les commandes, et l'état de la commande encodé dans
//! son type : une commande non payée n'a pas de méthode `expedier`.

use crate::types::{Centimes, Quantite, Reference};
use std::marker::PhantomData;

/// Les états possibles, sans données : de simples marqueurs de type.
pub struct Panier;
pub struct Payee;
pub struct Expediee;

pub struct Commande<Etat> {
    pub numero: u32,
    lignes: Vec<(Reference, Centimes, Quantite)>,
    transporteur: Option<String>,
    etat: PhantomData<Etat>,
}

impl<E> Commande<E> {
    pub fn total(&self) -> Centimes {
        self.lignes.iter().map(|(_, p, q)| p.fois(*q)).sum()
    }

    fn vers<F>(self) -> Commande<F> {
        Commande {
            numero: self.numero,
            lignes: self.lignes,
            transporteur: self.transporteur,
            etat: PhantomData,
        }
    }
}

impl Commande<Panier> {
    pub fn ajouter(mut self, r: Reference, prix: Centimes, q: impl Into<Quantite>) -> Self {
        self.lignes.push((r, prix, q.into()));
        self
    }

    /// Payer consomme le panier et rend une commande payée.
    pub fn payer(self) -> Commande<Payee> {
        self.vers()
    }
}

impl Commande<Payee> {
    pub fn expedier(mut self, transporteur: &str) -> Commande<Expediee> {
        self.transporteur = Some(transporteur.to_string());
        self.vers()
    }
}

impl Commande<Expediee> {
    pub fn suivi(&self) -> String {
        format!(
            "commande {} confiée à {}",
            self.numero,
            self.transporteur.as_deref().unwrap_or("?")
        )
    }
}

/// Le constructeur : des options nommées, des valeurs par défaut, une
/// validation à la fin.
#[derive(Default)]
pub struct Livraison {
    adresse: Option<String>,
    express: bool,
    instructions: Option<String>,
    creneau: Option<(u8, u8)>,
}

#[derive(Debug)]
pub struct LivraisonPrete {
    pub adresse: String,
    pub express: bool,
    pub instructions: Option<String>,
    pub creneau: (u8, u8),
}

impl Livraison {
    pub fn adresse(mut self, a: impl Into<String>) -> Self {
        self.adresse = Some(a.into());
        self
    }
    pub fn express(mut self) -> Self {
        self.express = true;
        self
    }
    pub fn instructions(mut self, i: impl Into<String>) -> Self {
        self.instructions = Some(i.into());
        self
    }
    pub fn creneau(mut self, debut: u8, fin: u8) -> Self {
        self.creneau = Some((debut, fin));
        self
    }
    pub fn construire(self) -> Result<LivraisonPrete, String> {
        let adresse = self.adresse.ok_or("adresse manquante")?;
        let creneau = self.creneau.unwrap_or((8, 18));
        if creneau.0 >= creneau.1 || creneau.1 > 22 {
            return Err(format!("créneau invalide : {}h-{}h", creneau.0, creneau.1));
        }
        Ok(LivraisonPrete {
            adresse,
            express: self.express,
            instructions: self.instructions,
            creneau,
        })
    }
}

/// Une commande vide, à l'état de panier.
pub fn nouvelle(numero: u32) -> Commande<Panier> {
    Commande {
        numero,
        lignes: Vec::new(),
        transporteur: None,
        etat: PhantomData,
    }
}
