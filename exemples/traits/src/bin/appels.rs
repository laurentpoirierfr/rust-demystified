//! Le coût d'un appel de méthode : générique (statique), objet trait
//! (dynamique), ou énumération. 10 millions de cartes, puis 10 millions de
//! moyens mélangés ; frais additionnés, meilleur de 5 passages.

use std::hint::black_box;
use std::time::Instant;
use traits::{
    BonAchat, Carte, Centimes, Moyen, MoyenDePaiement, Virement, total_frais, total_frais_dyn,
    total_frais_enum,
};

const N: usize = 10_000_000;

fn mesure(nom: &str, calcul: impl Fn() -> u64) {
    let mut meilleur = f64::MAX;
    let mut total = 0;
    for _ in 0..5 {
        let debut = Instant::now();
        total = black_box(calcul());
        meilleur = meilleur.min(debut.elapsed().as_secs_f64());
    }
    println!(
        "   {nom:<40} total {total:>10} · {:>6.1} ms",
        meilleur * 1e3
    );
}

/// La carte n° i : une commission de 0 à 19 pour mille.
fn carte(i: usize) -> Carte {
    Carte {
        numero: format!("{i:016}"),
        plafond: Centimes(5000),
        commission_pour_mille: (i % 20) as u32,
    }
}

/// Le moyen n° i d'un mélange : carte, virement, bon d'achat, à tour de rôle.
fn objet(i: usize) -> Box<dyn MoyenDePaiement> {
    match i % 3 {
        0 => Box::new(carte(i)),
        1 => Box::new(Virement {
            iban: format!("FR{i:025}"),
        }),
        _ => Box::new(BonAchat {
            code: format!("B{i}"),
            solde: Centimes(1000),
        }),
    }
}

fn variante(i: usize) -> Moyen {
    match i % 3 {
        0 => Moyen::Carte(carte(i)),
        1 => Moyen::Virement(Virement {
            iban: format!("FR{i:025}"),
        }),
        _ => Moyen::Bon(BonAchat {
            code: format!("B{i}"),
            solde: Centimes(1000),
        }),
    }
}

fn main() {
    let montant = Centimes(8740);

    println!("-- {N} cartes");
    let cartes: Vec<Carte> = (0..N).map(carte).collect();
    mesure("générique : Vec<Carte>", || {
        total_frais(black_box(&cartes), montant)
    });
    drop(cartes);
    let cartes_dyn: Vec<Box<dyn MoyenDePaiement>> = (0..N)
        .map(|i| Box::new(carte(i)) as Box<dyn MoyenDePaiement>)
        .collect();
    mesure("dyn : Vec<Box<dyn MoyenDePaiement>>", || {
        total_frais_dyn(black_box(&cartes_dyn), montant)
    });
    drop(cartes_dyn);
    let cartes_enum: Vec<Moyen> = (0..N).map(|i| Moyen::Carte(carte(i))).collect();
    mesure("énumération : Vec<Moyen>", || {
        total_frais_enum(black_box(&cartes_enum), montant)
    });
    drop(cartes_enum);

    println!("-- {N} moyens mélangés : carte, virement, bon");
    let objets: Vec<Box<dyn MoyenDePaiement>> = (0..N).map(objet).collect();
    mesure("dyn : Vec<Box<dyn MoyenDePaiement>>", || {
        total_frais_dyn(black_box(&objets), montant)
    });
    drop(objets);
    let variantes: Vec<Moyen> = (0..N).map(variante).collect();
    mesure("énumération : Vec<Moyen>", || {
        total_frais_enum(black_box(&variantes), montant)
    });
}
