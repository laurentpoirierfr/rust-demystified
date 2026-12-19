//! A.2 : les idiomes.

#![allow(dead_code, clippy::type_complexity)]

use std::collections::HashMap;

// ANCHOR: conversions
#[derive(Debug, PartialEq)]
pub struct Centimes(pub u64);

impl From<u32> for Centimes {
    fn from(c: u32) -> Self {
        Centimes(c as u64) // sans perte : `From`
    }
}

impl TryFrom<i64> for Centimes {
    type Error = String;
    fn try_from(c: i64) -> Result<Self, String> {
        u64::try_from(c)
            .map(Centimes)
            .map_err(|_| format!("montant négatif : {c}")) // avec échec : `TryFrom`
    }
}

fn conversions() -> (Centimes, Result<Centimes, String>, u8, u8) {
    let a: Centimes = 3490u32.into(); // `Into` vient avec `From`
    let b = Centimes::try_from(-5i64);
    let tronque = 300u32 as u8; // `as` tronque sans prévenir : 44
    let refuse = u8::try_from(300u32).unwrap_or(u8::MAX); // `try_from` prévient
    (a, b, tronque, refuse)
}
// ANCHOR_END: conversions

fn textes() -> (String, Vec<String>, Result<u32, std::num::ParseIntError>) {
    // ANCHOR: textes
    fn saluer(nom: &str) -> String {
        format!("Bonjour {nom}") // prendre `&str`, rendre `String`
    }
    let possede: String = String::from("Ana");
    let message = saluer(&possede); // `&String` devient `&str` tout seul

    let mut texte = String::with_capacity(32);
    texte.push_str("CAF-0042");
    texte.push(';');
    let champs: Vec<String> = texte
        .split(';')
        .filter(|c| !c.is_empty())
        .map(str::to_string)
        .collect();

    let quantite = "12".parse::<u32>(); // `parse` rend un `Result`
    // ANCHOR_END: textes
    (message, champs, quantite)
}

fn options() -> (u64, Option<u64>, Result<u64, &'static str>, String) {
    // ANCHOR: options
    let remise: Option<u64> = Some(10);
    let a_payer = remise.map(|r| 3490 - 3490 * r / 100).unwrap_or(3490);

    let stock: HashMap<&str, u64> = HashMap::from([("CAF-0042", 3)]);
    let reste = stock
        .get("CAF-0042")
        .copied()
        .and_then(|s| s.checked_sub(1));
    let trouve = stock.get("THE-0007").copied().ok_or("référence inconnue");

    let note: Option<String> = trouve.as_ref().ok().map(|n| n.to_string()); // ici : None
    let affichee = note.unwrap_or_default(); // la valeur par défaut du type : ""
    if let Some(r) = remise {
        assert_eq!(r, 10);
    }
    let Some(_) = remise else {
        panic!("pas de remise")
    };
    // ANCHOR_END: options
    (a_payer, reste, trouve, affichee)
}

fn iterateurs() -> (
    u64,
    Vec<(usize, char)>,
    HashMap<&'static str, u32>,
    Vec<i64>,
    bool,
) {
    let lignes = [("thé", 890, 2), ("café", 3490, 1), ("thé", 1290, 1)];
    // ANCHOR: iterateurs
    let total: u64 = lignes.iter().map(|&(_, prix, q)| prix * q).sum();
    let initiales: Vec<(usize, char)> = ["café", "thé"]
        .iter()
        .enumerate()
        .map(|(i, n)| (i, n.chars().next().unwrap()))
        .collect();

    let mut par_categorie: HashMap<&str, u32> = HashMap::new();
    for &(categorie, _, q) in &lignes {
        *par_categorie.entry(categorie).or_insert(0) += q as u32;
    }

    let prix = [3490i64, 3290, 3590];
    let ecarts: Vec<i64> = prix.windows(2).map(|w| w[1] - w[0]).collect();
    let tout_en_stock = [3, 1, 4].iter().all(|&s| s > 0);
    // ANCHOR_END: iterateurs
    (total, initiales, par_categorie, ecarts, tout_en_stock)
}

// ANCHOR: possession
fn possession() -> (String, String, Vec<u32>, String) {
    let nom = String::from("Moulin");
    let copie = nom.clone(); // copie explicite, sur le tas
    let longueur = |s: &str| s.len(); // emprunter quand on ne fait que lire
    assert_eq!(longueur(&nom), 6);

    let mut panier = vec![1, 2, 3];
    let vide = std::mem::take(&mut panier); // prendre en laissant la valeur par défaut
    panier.push(4);

    let mut statut = String::from("en attente");
    let ancien = std::mem::replace(&mut statut, "payée".into()); // échanger
    assert_eq!(ancien, "en attente");
    (copie, nom, vide, statut)
}
// ANCHOR_END: possession

// ANCHOR: construction
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Recherche {
    pub texte: String,
    pub prix_max: Option<u64>,
    pub en_stock: bool,
    pub page: u32,
}

fn construire() -> Recherche {
    Recherche {
        texte: "moulin".into(),
        en_stock: true,
        ..Default::default()
    } // le reste par défaut
}
// ANCHOR_END: construction

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_conversions() {
        assert_eq!(
            conversions(),
            (Centimes(3490), Err("montant négatif : -5".into()), 44, 255)
        );
    }

    #[test]
    fn les_textes() {
        let (message, champs, quantite) = textes();
        assert_eq!(message, "Bonjour Ana");
        assert_eq!(champs, ["CAF-0042"]);
        assert_eq!(quantite, Ok(12));
    }

    #[test]
    fn les_options() {
        assert_eq!(
            options(),
            (3141, Some(2), Err("référence inconnue"), String::new())
        );
    }

    #[test]
    fn les_iterateurs() {
        let (total, initiales, par_categorie, ecarts, tout_en_stock) = iterateurs();
        assert_eq!(total, 890 * 2 + 3490 + 1290);
        assert_eq!(initiales, [(0, 'c'), (1, 't')]);
        assert_eq!(par_categorie["thé"], 3);
        assert_eq!(ecarts, [-200, 300]);
        assert!(tout_en_stock);
    }

    #[test]
    fn la_possession() {
        assert_eq!(
            possession(),
            (
                "Moulin".into(),
                "Moulin".into(),
                vec![1, 2, 3],
                "payée".into()
            )
        );
    }

    #[test]
    fn la_construction() {
        let r = construire();
        assert_eq!((r.prix_max, r.page, r.en_stock), (None, 0, true));
    }
}
