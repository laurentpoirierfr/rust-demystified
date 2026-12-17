//! Importer un catalogue d'un million de lignes : en empruntant au texte, ou
//! en copiant chaque champ. Un allocateur compteur dit combien d'allocations
//! et d'octets chaque façon demande ; l'horloge dit combien de temps.

use durees::{catalogue, lire_empruntee, lire_possedee};
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

struct Compteur;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static OCTETS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Compteur {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Relaxed);
        OCTETS.fetch_add(layout.size(), Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATEUR: Compteur = Compteur;

fn mesure<T>(nom: &str, calcul: impl Fn() -> Vec<T>) {
    let mut meilleur = f64::MAX;
    let (mut allocations, mut octets, mut lignes) = (0, 0, 0);
    for _ in 0..5 {
        let (a0, o0) = (ALLOCATIONS.load(Relaxed), OCTETS.load(Relaxed));
        let debut = Instant::now();
        let resultat = black_box(calcul());
        meilleur = meilleur.min(debut.elapsed().as_secs_f64());
        allocations = ALLOCATIONS.load(Relaxed) - a0;
        octets = OCTETS.load(Relaxed) - o0;
        lignes = resultat.len();
    }
    println!(
        "   {nom:<9} {lignes} lignes · {allocations:>9} allocations · {:>5} Mio alloués · {:>5.1} ms",
        octets >> 20,
        meilleur * 1e3
    );
}

fn main() {
    let texte = catalogue(1_000_000);
    println!(
        "-- texte importé : {} Mio, {} lignes",
        texte.len() >> 20,
        texte.lines().count()
    );
    println!("   {}", texte.lines().nth(3).unwrap());
    mesure("emprunté", || {
        texte.lines().filter_map(lire_empruntee).collect()
    });
    mesure("copié", || {
        texte.lines().filter_map(lire_possedee).collect()
    });
}
