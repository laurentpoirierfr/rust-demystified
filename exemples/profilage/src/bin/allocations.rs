//! Compte les allocations d'une recherche, avec dhat comme allocateur.

use profilage::{Produit, catalogue, rechercher, rechercher_naif};

type Recherche = for<'a> fn(&'a [Produit], &str) -> Vec<&'a Produit>;

#[global_allocator]
static ALLOCATEUR: dhat::Alloc = dhat::Alloc;

fn main() {
    let _profileur = dhat::Profiler::builder().testing().build();
    let produits = catalogue(50_000);
    for (nom, version) in [
        ("naif", rechercher_naif as Recherche),
        ("rapide", rechercher),
    ] {
        let avant = dhat::HeapStats::get();
        let trouves = version(&produits, "café");
        let apres = dhat::HeapStats::get();
        println!(
            "   {nom:<7} {:>7} allocations, {:>12} octets alloués, {} résultats",
            apres.total_blocks - avant.total_blocks,
            apres.total_bytes - avant.total_bytes,
            trouves.len()
        );
    }
}
