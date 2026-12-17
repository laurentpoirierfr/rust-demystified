//! Chercher un produit par référence : parcours, dichotomie, HashMap
//! (SipHash et FNV), BTreeMap. 1 000 recherches réussies (100 pour le
//! parcours), meilleur de 5.

use collections::{Index, Produit, catalogue};
use std::hint::black_box;
use std::time::Instant;

fn mesure(
    nom: &str,
    index: &Index,
    references: &[String],
    f: for<'a> fn(&'a Index, &str) -> Option<&'a Produit>,
) {
    let mut meilleur = f64::MAX;
    let mut trouves = 0;
    for _ in 0..5 {
        let debut = Instant::now();
        trouves = references
            .iter()
            .filter(|r| f(black_box(index), r).is_some())
            .count();
        meilleur = meilleur.min(debut.elapsed().as_secs_f64());
    }
    let ns = meilleur * 1e9 / references.len() as f64;
    println!("   {nom:<22} {trouves:>5} trouvés · {ns:>9.1} ns par recherche");
}

fn main() {
    for n in [100, 10_000, 1_000_000] {
        let index = Index::new(catalogue(n));
        // 1 000 références existantes, réparties sur tout le catalogue.
        let references: Vec<String> = (0..1000)
            .map(|i| format!("REF-{:06}", i * 7919 % n))
            .collect();
        println!("-- {n} produits");
        // Le parcours est trop lent pour 1 000 recherches sur un million : 100.
        mesure(
            "Vec, parcours",
            &index,
            &references[..100],
            Index::par_parcours,
        );
        mesure(
            "Vec trié, dichotomie",
            &index,
            &references,
            Index::par_dichotomie,
        );
        mesure("HashMap (SipHash)", &index, &references, Index::par_hash);
        mesure("HashMap (FNV)", &index, &references, Index::par_fnv);
        mesure("BTreeMap", &index, &references, Index::par_btree);
    }
}
