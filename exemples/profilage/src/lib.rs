//! Chapitre V.8 : la recherche dans le catalogue, en deux versions. La
//! première est écrite sans penser aux performances ; la seconde corrige ce
//! que le profileur a montré.

use memchr::memmem::Finder;

/// Un produit du catalogue.
pub struct Produit {
    pub reference: String,
    pub nom: String,
    pub description: String,
    /// Nom et description en minuscules, calculés une fois (version rapide).
    texte: String,
}

const NOMS: [&str; 8] = [
    "Moulin à café",
    "Théière",
    "Bouilloire",
    "Cafetière",
    "Tasse",
    "Balance",
    "Carafe",
    "Filtre",
];
const MOTS: [&str; 16] = [
    "manuel",
    "électrique",
    "inox",
    "céramique",
    "verre",
    "réglable",
    "précis",
    "léger",
    "Café",
    "thé",
    "fonte",
    "bois",
    "isotherme",
    "conique",
    "Élégant",
    "robuste",
];

/// Un catalogue de `n` produits, toujours le même (générateur à graine fixe).
pub fn catalogue(n: usize) -> Vec<Produit> {
    let mut graine: u64 = 2026;
    let mut suivant = move || {
        graine = graine
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (graine >> 33) as usize
    };
    (0..n)
        .map(|i| {
            let nom = format!(
                "{} {}",
                NOMS[suivant() % NOMS.len()],
                MOTS[suivant() % MOTS.len()]
            );
            let description: Vec<&str> = (0..20).map(|_| MOTS[suivant() % MOTS.len()]).collect();
            let description = description.join(" ");
            let texte = format!("{nom} {description}").to_lowercase();
            Produit {
                reference: format!("REF-{i:05}"),
                nom,
                description,
                texte,
            }
        })
        .collect()
}

/// Première version : les dix produits où la requête apparaît le plus souvent.
pub fn rechercher_naif<'a>(produits: &'a [Produit], requete: &str) -> Vec<&'a Produit> {
    let motif = regex::Regex::new(&regex::escape(&requete.to_lowercase())).unwrap();
    let mut trouves: Vec<(usize, &Produit)> = produits
        .iter()
        .filter_map(|p| {
            let texte = format!("{} {}", p.nom, p.description).to_lowercase();
            let n = motif.find_iter(&texte).count();
            (n > 0).then_some((n, p))
        })
        .collect();
    trouves.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.reference.cmp(&b.1.reference)));
    trouves.into_iter().take(10).map(|(_, p)| p).collect()
}

/// Seconde version : texte en minuscules précalculé, recherche sans
/// allocation, et seuls les dix meilleurs sont triés.
pub fn rechercher<'a>(produits: &'a [Produit], requete: &str) -> Vec<&'a Produit> {
    let requete = requete.to_lowercase();
    let motif = Finder::new(&requete);
    let mut trouves: Vec<(usize, &Produit)> = produits
        .iter()
        .filter_map(|p| {
            let n = motif.find_iter(p.texte.as_bytes()).count();
            (n > 0).then_some((n, p))
        })
        .collect();
    let ordre = |a: &(usize, &Produit), b: &(usize, &Produit)| {
        b.0.cmp(&a.0).then(a.1.reference.cmp(&b.1.reference))
    };
    if trouves.len() > 10 {
        trouves.select_nth_unstable_by(10, ordre);
        trouves.truncate(10);
    }
    trouves.sort_by(ordre);
    trouves.into_iter().map(|(_, p)| p).collect()
}

/// Les requêtes de la démonstration.
pub const REQUETES: [&str; 4] = ["café", "inox", "Élégant", "thé"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_deux_versions_rendent_les_memes_produits() {
        let produits = catalogue(5_000);
        for r in REQUETES {
            let a: Vec<&str> = rechercher_naif(&produits, r)
                .iter()
                .map(|p| p.reference.as_str())
                .collect();
            let b: Vec<&str> = rechercher(&produits, r)
                .iter()
                .map(|p| p.reference.as_str())
                .collect();
            assert_eq!(a, b, "requête {r}");
            assert_eq!(a.len(), 10);
        }
    }
}
