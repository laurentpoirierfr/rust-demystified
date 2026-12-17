//! Construire un long texte : format! et +, ou write! dans un seul tampon.
//! Un allocateur compteur dit combien d'allocations chaque façon demande.

use std::alloc::{GlobalAlloc, Layout, System};
use std::fmt::Write;
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;
use texte::slug;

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
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, taille: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Relaxed);
        unsafe { System.realloc(ptr, layout, taille) }
    }
}

#[global_allocator]
static ALLOCATEUR: Compteur = Compteur;

const N: u32 = 100_000;

fn par_format() -> String {
    let mut texte = String::new();
    for i in 0..N {
        texte = texte + &format!("REF-{i:06};Produit {i};{},{:02}\n", i % 100, i % 7);
    }
    texte
}

fn par_push_format() -> String {
    let mut texte = String::new();
    for i in 0..N {
        texte.push_str(&format!(
            "REF-{i:06};Produit {i};{},{:02}\n",
            i % 100,
            i % 7
        ));
    }
    texte
}

fn par_write() -> String {
    let mut texte = String::new();
    for i in 0..N {
        writeln!(texte, "REF-{i:06};Produit {i};{},{:02}", i % 100, i % 7).unwrap();
    }
    texte
}

fn par_write_capacite() -> String {
    let mut texte = String::with_capacity(N as usize * 32);
    for i in 0..N {
        writeln!(texte, "REF-{i:06};Produit {i};{},{:02}", i % 100, i % 7).unwrap();
    }
    texte
}

fn mesure(nom: &str, f: fn() -> String) {
    let mut meilleur = f64::MAX;
    let (mut allocations, mut octets) = (0, 0);
    for _ in 0..5 {
        let avant = ALLOCATIONS.load(Relaxed);
        let debut = Instant::now();
        let texte = black_box(f());
        meilleur = meilleur.min(debut.elapsed().as_secs_f64());
        allocations = ALLOCATIONS.load(Relaxed) - avant;
        octets = texte.len();
    }
    println!(
        "   {nom:<34} {octets} octets · {allocations:>6} allocations · {:>5.1} ms",
        meilleur * 1e3
    );
}

fn main() {
    println!("-- un export CSV de {N} lignes");
    mesure("texte = texte + &format!(…)", par_format);
    mesure("texte.push_str(&format!(…))", par_push_format);
    mesure("writeln!(texte, …)", par_write);
    mesure("writeln! + with_capacity", par_write_capacite);

    println!("-- slugs");
    for libelle in [
        "Théière en fonte, 1,2 L",
        "Œuf à la coque",
        "Café Éthiopie — 250 g",
        "  --Café--  ",
    ] {
        println!("   {libelle:<26} → {}", slug(libelle));
    }
}
