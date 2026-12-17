//! Des expressions régulières : valider des références, un temps linéaire
//! garanti, et ce que la crate regex refuse.

use regex::Regex;
use std::sync::LazyLock;
use std::time::Instant;

/// Compilée une seule fois, à la première utilisation.
static REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?<rayon>[A-Z]{3})-(?<numero>\d{4})(?:-(?<variante>[a-z]+))?$").unwrap()
});

fn main() {
    println!("-- des références produit");
    for texte in [
        "CAF-0042",
        "CAF-0042-noir",
        "caf-0042",
        "CAF-42",
        "CAF-0042 ",
        "THÉ-0001",
    ] {
        match REFERENCE.captures(texte) {
            Some(c) => println!(
                "   {:<17} valide : rayon {}, numéro {}, variante {:?}",
                format!("{texte:?}"),
                &c["rayon"],
                &c["numero"],
                c.name("variante").map(|m| m.as_str())
            ),
            None => println!("   {:<17} invalide", format!("{texte:?}")),
        }
    }

    println!("-- un motif piège : (a+)+$");
    let piege = Regex::new(r"(a+)+$").unwrap();
    piege.is_match("aab"); // premier appel : construction des automates
    for n in [25, 1_000, 100_000, 1_000_000] {
        for fin in ["b", ""] {
            let texte = format!("{}{fin}", "a".repeat(n));
            let debut = Instant::now();
            let trouve = piege.find(&texte).map(|m| m.len());
            println!(
                "   {n:>9} « a »{:<4} : find = {:<15} en {:>9} ns",
                if fin.is_empty() { "" } else { " + b" },
                format!("{trouve:?}"),
                debut.elapsed().as_nanos() / 100 * 100
            );
        }
    }

    println!("-- ce que la crate regex refuse");
    for motif in [r"(\w+) \1", r"prix(?=€)"] {
        let erreur = Regex::new(motif).unwrap_err().to_string();
        let derniere = erreur.lines().last().unwrap_or_default();
        println!("   {motif:<12} {derniere}");
    }
}
