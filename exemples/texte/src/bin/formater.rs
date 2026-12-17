//! format!, Display et les options du Formatter ; aligner des libellés.

use std::fmt;
use unicode_width::UnicodeWidthStr;

struct Centimes(i64);

impl fmt::Display for Centimes {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let signe = if self.0 < 0 {
            "-"
        } else if f.sign_plus() {
            "+"
        } else {
            ""
        };
        let texte = format!("{signe}{},{:02} €", self.0.abs() / 100, self.0.abs() % 100);
        // pad respecte la largeur, l'alignement et le remplissage demandés.
        f.pad(&texte)
    }
}

#[derive(Debug)]
#[allow(dead_code)]
struct Ligne {
    libelle: &'static str,
    quantite: u32,
}

fn main() {
    let prix = Centimes(3490);
    println!("-- options de format");
    println!(
        "   [{prix}] [{prix:>12}] [{prix:<12}] [{prix:^12}] [{prix:*>12}] [{:+}]",
        Centimes(250)
    );
    println!(
        "   [{:8.3}] [{:08.2}] [{:x}] [{:#b}] [{:e}]",
        1.23456, -2.5, 255, 5, 1234.5
    );
    let largeur = 10;
    println!(
        "   largeur en paramètre : [{:>largeur$}] [{:>1$}]",
        "Moulin", 8
    );
    println!(
        "   Debug : {:?}",
        Ligne {
            libelle: "Moulin",
            quantite: 2
        }
    );
    println!(
        "   Debug joli :\n{:#?}",
        Ligne {
            libelle: "Filtre",
            quantite: 10
        }
    );

    let lignes = [
        ("Moulin", 3490),
        ("Théière", 2450),
        ("Cafe\u{301} moulu", 890),
        ("Thé 🍵", 690),
        ("急須 (théière)", 3900),
    ];
    println!("-- {{:<16}} compte des char");
    for (libelle, centimes) in lignes {
        println!("   |{libelle:<16}|{:>10}|", Centimes(centimes));
    }
    println!("-- largeur d'affichage (unicode-width)");
    for (libelle, centimes) in lignes {
        let vide = 16usize.saturating_sub(libelle.width());
        println!(
            "   |{libelle}{}|{:>10}|",
            " ".repeat(vide),
            Centimes(centimes)
        );
    }
    for (libelle, _) in lignes {
        println!(
            "   {libelle:<16} octets {:>2} · char {:>2} · colonnes {:>2}",
            libelle.len(),
            libelle.chars().count(),
            libelle.width()
        );
    }
}
