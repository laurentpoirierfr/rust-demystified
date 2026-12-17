//! Les ordres de tri du catalogue : par prix, par catégorie puis prix
//! décroissant, stabilité, et les noms accentués.

use std::cmp::Reverse;

#[derive(Debug)]
struct Ligne {
    nom: &'static str,
    categorie: &'static str,
    centimes: u32,
}

fn noms(lignes: &[Ligne]) -> Vec<&str> {
    lignes.iter().map(|l| l.nom).collect()
}

fn main() {
    let mut lignes = vec![
        Ligne {
            nom: "Moulin manuel",
            categorie: "moulins",
            centimes: 3490,
        },
        Ligne {
            nom: "Filtre papier",
            categorie: "filtres",
            centimes: 290,
        },
        Ligne {
            nom: "Moulin électrique",
            categorie: "moulins",
            centimes: 7990,
        },
        Ligne {
            nom: "Filtre inox",
            categorie: "filtres",
            centimes: 1290,
        },
        Ligne {
            nom: "Éthiopie 250 g",
            categorie: "café",
            centimes: 890,
        },
        Ligne {
            nom: "Brésil 250 g",
            categorie: "café",
            centimes: 690,
        },
        Ligne {
            nom: "Tasse",
            categorie: "tasses",
            centimes: 890,
        },
    ];

    lignes.sort_by_key(|l| l.centimes);
    println!("-- par prix croissant : {:?}", noms(&lignes));

    // Tri stable : à prix égal, l'ordre précédent est conservé.
    println!(
        "   à 8,90 € : {:?}",
        lignes
            .iter()
            .filter(|l| l.centimes == 890)
            .map(|l| l.nom)
            .collect::<Vec<_>>()
    );

    lignes.sort_by(|a, b| {
        a.categorie
            .cmp(b.categorie)
            .then_with(|| b.centimes.cmp(&a.centimes))
    });
    println!("-- par catégorie, puis prix décroissant :");
    for l in &lignes {
        println!("   {:<8} {:<18} {:>5}", l.categorie, l.nom, l.centimes);
    }

    lignes.sort_by_key(|l| (Reverse(l.centimes), l.nom));
    println!("-- par prix décroissant, puis nom : {:?}", noms(&lignes));

    lignes.sort_by_key(|l| l.nom);
    println!("-- par nom, ordre des octets : {:?}", noms(&lignes));
    lignes.sort_by_cached_key(|l| l.nom.to_lowercase().replace(['É', 'é'], "e"));
    println!("-- par nom, accents ramenés : {:?}", noms(&lignes));
}
