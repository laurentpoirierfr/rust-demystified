//! A.1 : la syntaxe.

#![allow(dead_code, clippy::let_and_return)]

#[cfg(test)]
mod variables {
    #[test]
    fn variables() {
        // ANCHOR: variables
        let quantite = 3; // immuable, type déduit (i32)
        let mut stock: u32 = 10; // modifiable, type écrit
        stock -= quantite;
        let stock = stock.to_string(); // masquage : un nouveau `stock`, d'un autre type
        const TVA_POUR_MILLE: u32 = 200; // constante, type obligatoire
        static BOUTIQUE: &str = "Rust & Thé"; // une seule adresse en mémoire
        // ANCHOR_END: variables
        assert_eq!(
            (stock.as_str(), TVA_POUR_MILLE, BOUTIQUE),
            ("7", 200, "Rust & Thé")
        );
    }

    #[test]
    fn types() {
        // ANCHOR: types
        let prix: u64 = 3490; // entiers : i8 à i128, u8 à u128, isize, usize
        let note: f64 = 4.5; // flottants : f32, f64
        let payee: bool = true;
        let initiale: char = 'é'; // un point de code Unicode, 4 octets
        let ligne: (&str, u32) = ("CAF-0042", 2); // tuple
        let tailles: [u32; 3] = [250, 500, 1000]; // tableau, taille fixe
        let deux: &[u32] = &tailles[..2]; // tranche : une vue sur des éléments contigus
        let nom: &str = "Moulin"; // tranche de texte, empruntée
        let libelle: String = format!("{nom} à {},{:02} €", prix / 100, prix % 100); // texte possédé
        // ANCHOR_END: types
        assert_eq!(
            (note, payee, initiale, ligne.1, deux.len()),
            (4.5, true, 'é', 2, 2)
        );
        assert_eq!(libelle, "Moulin à 34,90 €");
    }
}

// ANCHOR: fonctions
/// Le prix TTC, arrondi au centime. La dernière expression, sans `;`, est la valeur rendue.
fn ttc(ht_centimes: u64, tva_pour_mille: u64) -> u64 {
    (ht_centimes * (1000 + tva_pour_mille) + 500) / 1000
}

/// Rendre tôt avec `return` ; plusieurs valeurs avec un tuple.
fn decouper(centimes: u64) -> (u64, u64) {
    if centimes == 0 {
        return (0, 0);
    }
    (centimes / 100, centimes % 100)
}
// ANCHOR_END: fonctions

// ANCHOR: structures
#[derive(Debug, Clone, PartialEq)]
pub struct Produit {
    pub reference: String,
    pub prix_centimes: u64,
    stock: u32, // privé : visible dans ce module seulement
}

impl Produit {
    /// Fonction associée (sans `self`) : un constructeur, par convention `new`.
    pub fn new(reference: &str, prix_centimes: u64) -> Self {
        Produit {
            reference: reference.to_string(),
            prix_centimes,
            stock: 0,
        }
    }

    /// Méthode qui lit : `&self`.
    pub fn disponible(&self) -> bool {
        self.stock > 0
    }

    /// Méthode qui modifie : `&mut self`.
    pub fn reapprovisionner(&mut self, quantite: u32) {
        self.stock += quantite;
    }
}

/// Structure tuple : un type enveloppe (newtype).
pub struct Centimes(pub u64);
// ANCHOR_END: structures

// ANCHOR: enumerations
pub enum Paiement {
    Carte { fin: String },
    Virement,
    EnPlusieursFois(u8),
}

fn libelle(p: &Paiement) -> String {
    match p {
        Paiement::Carte { fin } => format!("carte se terminant par {fin}"),
        Paiement::Virement => "virement".to_string(),
        Paiement::EnPlusieursFois(n @ 2..=4) => format!("en {n} fois"),
        Paiement::EnPlusieursFois(n) => format!("{n} fois : refusé"),
    }
}

fn frais(poids_grammes: u32) -> Option<u64> {
    let tranche = match poids_grammes {
        0 => return None,
        1..=1000 => 490,
        1001..=5000 => 890,
        _ => 1490,
    };
    Some(tranche)
}
// ANCHOR_END: enumerations

fn boucles() -> (u32, u64, Option<usize>) {
    // ANCHOR: boucles
    let mut total = 0;
    for quantite in [1, 3, 2] {
        total += quantite;
    }
    for i in 0..3 {
        total += i; // de 0 à 2 ; `0..=3` inclut 3
    }

    let mut pile = vec![3490, 890];
    while let Some(prix) = pile.pop() {
        if prix < 1000 {
            continue;
        }
    }

    let mut essais = 0;
    let delai = loop {
        essais += 1;
        if essais == 3 {
            break 100 * essais; // `loop` rend une valeur
        }
    };

    let creneaux = [[false, false], [false, true]];
    let mut trouve = None;
    'jours: for (jour, heures) in creneaux.iter().enumerate() {
        for libre in heures {
            if *libre {
                trouve = Some(jour);
                break 'jours; // sortir des deux boucles
            }
        }
    }
    // ANCHOR_END: boucles
    (total, delai, trouve)
}

fn fermetures() -> (Vec<u64>, u32) {
    // ANCHOR: closures
    let remise = 10; // capturée par la fermeture
    let remiser = |prix: u64| prix - prix * remise / 100;
    let soldes: Vec<u64> = [3490, 890].into_iter().map(remiser).collect();

    let mut compteur = 0;
    let mut compter = || compteur += 1; // capture modifiable : FnMut
    compter();
    compter();

    let nom = String::from("Moulin");
    let tache = move || nom.len(); // `move` : la fermeture prend `nom`
    // ANCHOR_END: closures
    assert_eq!(tache(), 6);
    (soldes, compteur)
}

// ANCHOR: traits
pub trait Affichable {
    fn titre(&self) -> String;

    /// Méthode par défaut, remplaçable par chaque type.
    fn bandeau(&self) -> String {
        format!("** {} **", self.titre())
    }
}

impl Affichable for Produit {
    fn titre(&self) -> String {
        self.reference.clone()
    }
}

/// Générique, résolu à la compilation (une version par type).
fn le_moins_cher<T: PartialOrd + Copy>(prix: &[T]) -> Option<T> {
    prix.iter()
        .copied()
        .reduce(|a, b| if b < a { b } else { a })
}

/// Les contraintes longues s'écrivent dans une clause `where`.
fn bandeaux<A>(articles: &[A]) -> Vec<String>
where
    A: Affichable,
{
    articles.iter().map(|a| a.bandeau()).collect()
}

/// Objet de trait : le type exact est choisi à l'exécution, l'appel passe par une table.
fn titres(articles: &[Box<dyn Affichable>]) -> Vec<String> {
    articles.iter().map(|a| a.titre()).collect()
}
// ANCHOR_END: traits

// ANCHOR: erreurs
#[derive(Debug, PartialEq)]
pub enum ErreurCommande {
    QuantiteIllisible(String),
    StockInsuffisant { demande: u32, disponible: u32 },
}

fn commander(saisie: &str, stock: u32) -> Result<u32, ErreurCommande> {
    let quantite: u32 = saisie
        .trim()
        .parse()
        .map_err(|_| ErreurCommande::QuantiteIllisible(saisie.into()))?;
    if quantite > stock {
        return Err(ErreurCommande::StockInsuffisant {
            demande: quantite,
            disponible: stock,
        });
    }
    Ok(stock - quantite)
}

/// `?` marche aussi sur `Option` : `None` est rendu aussitôt.
fn premiere_reference(lignes: &[&str]) -> Option<char> {
    let ligne = lignes.first()?;
    ligne.chars().next()
}
// ANCHOR_END: erreurs

// ANCHOR: modules
pub mod catalogue {
    pub struct Fiche; // visible partout où `catalogue` l'est

    pub(crate) fn indexer() {} // visible dans la crate seulement

    fn verifier() {} // privé au module

    pub mod promotions {
        pub fn du_jour() -> u8 {
            super::verifier(); // le module parent
            20
        }
    }
}

pub use catalogue::Fiche;
use catalogue::promotions::du_jour; // raccourci local // réexportation : `aide_memoire::syntaxe::Fiche`
// ANCHOR_END: modules

pub fn remise_du_jour() -> u8 {
    du_jour()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fonctions() {
        assert_eq!(ttc(2908, 200), 3490);
        assert_eq!(decouper(3490), (34, 90));
    }

    #[test]
    fn structures() {
        let mut p = Produit::new("CAF-0042", 3490);
        assert!(!p.disponible());
        p.reapprovisionner(3);
        assert!(p.disponible());
        assert_eq!(Centimes(5).0, 5);
    }

    #[test]
    fn enumerations() {
        assert_eq!(
            libelle(&Paiement::Carte { fin: "7890".into() }),
            "carte se terminant par 7890"
        );
        assert_eq!(libelle(&Paiement::Virement), "virement");
        assert_eq!(libelle(&Paiement::EnPlusieursFois(3)), "en 3 fois");
        assert_eq!(libelle(&Paiement::EnPlusieursFois(10)), "10 fois : refusé");
        assert_eq!(
            (frais(0), frais(1000), frais(1001), frais(9000)),
            (None, Some(490), Some(890), Some(1490))
        );
    }

    #[test]
    fn controle() {
        assert_eq!(boucles(), (9, 300, Some(1)));
        assert_eq!(fermetures(), (vec![3141, 801], 2));
    }

    #[test]
    fn traits_et_generiques() {
        let p = Produit::new("CAF-0042", 3490);
        assert_eq!(p.bandeau(), "** CAF-0042 **");
        assert_eq!(le_moins_cher(&[3490, 890, 4590]), Some(890));
        assert_eq!(le_moins_cher::<f64>(&[]), None);
        assert_eq!(bandeaux(std::slice::from_ref(&p)), ["** CAF-0042 **"]);
        assert_eq!(titres(&[Box::new(p)]), ["CAF-0042"]);
    }

    #[test]
    fn erreurs() {
        assert_eq!(commander(" 3 ", 10), Ok(7));
        assert_eq!(
            commander("trois", 10),
            Err(ErreurCommande::QuantiteIllisible("trois".into()))
        );
        assert_eq!(
            commander("12", 10),
            Err(ErreurCommande::StockInsuffisant {
                demande: 12,
                disponible: 10
            })
        );
        assert_eq!(premiere_reference(&["CAF-0042"]), Some('C'));
        assert_eq!(premiere_reference(&[]), None);
    }

    #[test]
    fn modules() {
        catalogue::indexer();
        let _ = Fiche;
        assert_eq!(remise_du_jour(), 20);
    }
}
