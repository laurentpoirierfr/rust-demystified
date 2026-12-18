//! Profile 100 recherches par échantillonnage (pprof, 997 fois par seconde),
//! écrit un graphe de flammes, et affiche les fonctions les plus présentes.
//!   profil naif|rapide <fichier.svg>

use profilage::{REQUETES, catalogue, rechercher, rechercher_naif};
use std::collections::HashMap;
use std::time::Instant;

/// Le nom court d'une fonction : sans le hachage ni les chemins de modules.
fn court(nom: &str) -> String {
    let nom = match nom.rsplit_once("::h") {
        Some((debut, h)) if h.len() == 16 => debut,
        _ => nom,
    };
    let chemins = regex::Regex::new(r"(?:[a-z_][a-z0-9_]*::)+([a-z_][a-z0-9_]*)").unwrap();
    chemins.replace_all(nom, "$1").into_owned()
}

fn main() {
    let version = std::env::args().nth(1).unwrap_or_default();
    let sortie = std::env::args().nth(2).unwrap_or("flammes.svg".into());
    let produits = catalogue(50_000);
    let garde = pprof::ProfilerGuardBuilder::default()
        .frequency(997)
        .blocklist(&["libc", "libgcc", "pthread", "vdso"])
        .build()
        .unwrap();
    let debut = Instant::now();
    let mut total = 0;
    for i in 0..100 {
        let r = REQUETES[i % REQUETES.len()];
        total += if version == "naif" {
            rechercher_naif(&produits, r).len()
        } else {
            rechercher(&produits, r).len()
        };
    }
    let duree = debut.elapsed();
    let rapport = garde.report().build().unwrap();
    rapport
        .flamegraph(std::fs::File::create(&sortie).unwrap())
        .unwrap();

    // Pour chaque fonction : en propre (au sommet de la pile) et en tout
    // (n'importe où dans la pile).
    let mut propre: HashMap<String, isize> = HashMap::new();
    let mut inclus: HashMap<String, isize> = HashMap::new();
    let mut echantillons = 0;
    for (pile, n) in &rapport.data {
        echantillons += n;
        let noms: Vec<String> = pile
            .frames
            .iter()
            .flatten()
            .map(|s| court(&s.name()))
            .collect();
        if let Some(sommet) = noms.first() {
            *propre.entry(sommet.clone()).or_default() += n;
        }
        let mut vus: Vec<&String> = noms.iter().collect();
        vus.sort();
        vus.dedup();
        for nom in vus {
            *inclus.entry(nom.clone()).or_default() += n;
        }
    }
    println!(
        "-- {version} : 100 recherches en {:.2} s, {total} résultats, {echantillons} échantillons",
        duree.as_secs_f64()
    );
    let mut tri: Vec<(&String, &isize)> = propre.iter().collect();
    tri.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("   en propre (sommet de la pile)");
    for (nom, n) in tri.iter().take(6) {
        println!(
            "   {:>5.1} %  {nom}",
            **n as f64 * 100.0 / echantillons as f64
        );
    }
    println!("   en tout (n'importe où dans la pile)");
    // Le démarrage du programme est dans toutes les piles : on le retire.
    let demarrage = [
        "_start",
        "catch_unwind",
        "do_call",
        "lang_start",
        "main",
        "call_once",
    ];
    let mut tri: Vec<(&String, &isize)> = inclus
        .iter()
        .filter(|(nom, _)| {
            !nom.contains('{')
                && !demarrage.iter().any(|d| {
                    nom.starts_with("__") || nom.starts_with(d) || nom.contains(&format!("::{d}"))
                })
        })
        .collect();
    tri.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (nom, n) in tri.iter().take(6) {
        println!(
            "   {:>5.1} %  {nom}",
            **n as f64 * 100.0 / echantillons as f64
        );
    }
}
