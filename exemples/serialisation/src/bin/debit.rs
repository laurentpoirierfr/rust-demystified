//! 100 000 commandes : écrire et relire le JSON, en chaînes possédées ou
//! empruntées. Un allocateur compteur compte les allocations.

use serde::Deserialize;
use serialisation::{Commande, Ligne, Paiement, exemple};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

struct Compteur;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Compteur {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATEUR: Compteur = Compteur;

/// La même ligne, qui emprunte ses chaînes au texte JSON.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
struct LigneEmpruntee<'a> {
    reference: &'a str,
    quantite: u32,
    prix_unitaire: &'a str,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct CommandeEmpruntee<'a> {
    id: u64,
    client: &'a str,
    #[serde(borrow)]
    lignes: Vec<LigneEmpruntee<'a>>,
}

fn mesure<T>(nom: &str, f: impl Fn() -> T) -> T {
    let avant = ALLOCATIONS.load(Relaxed);
    let debut = Instant::now();
    let r = f();
    println!(
        "   {nom:<30} {:>5} ms · {:>7} allocations",
        debut.elapsed().as_millis(),
        ALLOCATIONS.load(Relaxed) - avant
    );
    r
}

fn main() {
    let commandes: Vec<Commande> = (0..100_000)
        .map(|i| {
            let mut c = exemple();
            c.numero = i;
            c.lignes.push(Ligne {
                reference: format!("REF-{i}"),
                ..c.lignes[0].clone()
            });
            if i % 3 == 0 {
                c.paiement = Paiement::Virement {
                    iban: "FR7630006000011234567890189".into(),
                };
            }
            c
        })
        .collect();
    println!("-- 100 000 commandes de 3 lignes");
    let json = mesure("écrire (to_string)", || {
        serde_json::to_string(&commandes).unwrap()
    });
    println!("   {} Mo de JSON", json.len() / 1_000_000);
    let relues: Vec<Commande> = mesure("relire, chaînes possédées", || {
        serde_json::from_str(&json).unwrap()
    });
    let empruntees: Vec<CommandeEmpruntee> = mesure("relire, chaînes empruntées", || {
        serde_json::from_str(&json).unwrap()
    });
    println!(
        "   {} et {} commandes relues",
        relues.len(),
        empruntees.len()
    );
}
