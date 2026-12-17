//! String et &str, octets et caractères.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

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

/// Prend un &str : accepte une String, un littéral, une tranche.
fn est_un_moulin(nom: &str) -> bool {
    nom.get(..6)
        .is_some_and(|debut| debut.eq_ignore_ascii_case("moulin"))
}

/// Prend une String : l'appelant doit en céder une, ou en fabriquer une.
fn est_un_moulin_string(nom: String) -> bool {
    nom.get(..6)
        .is_some_and(|debut| debut.eq_ignore_ascii_case("moulin"))
}

fn compte<T>(nom: &str, f: impl FnOnce() -> T) -> T {
    let avant = ALLOCATIONS.load(Relaxed);
    let r = f();
    println!(
        "   {nom:<44} {} allocations",
        ALLOCATIONS.load(Relaxed) - avant
    );
    r
}

fn main() {
    let nom = "Théière en fonte";
    println!("-- « {nom} »");
    println!(
        "   len() = {} octets, chars().count() = {} caractères",
        nom.len(),
        nom.chars().count()
    );
    println!("   octets : {:?}", &nom.as_bytes()[..6]);
    println!(
        "   caractères : {:?}",
        nom.chars().take(5).collect::<Vec<_>>()
    );
    println!(
        "   tailles : &str {} octets, String {} octets",
        size_of::<&str>(),
        size_of::<String>()
    );

    println!("-- tranches");
    println!("   &nom[0..2] = {:?}", &nom[0..2]);
    println!("   &nom[0..4] = {:?}", &nom[0..4]);
    println!("   nom.get(0..3) = {:?}", nom.get(0..3));
    println!("   premier mot : {:?}", nom.split_whitespace().next());

    println!("-- 1000 appels");
    let noms: Vec<String> = (0..1000).map(|i| format!("Moulin n°{i}")).collect();
    compte("est_un_moulin(&String)", || {
        noms.iter().filter(|n| est_un_moulin(n)).count()
    });
    compte("est_un_moulin(\"littéral\")", || {
        (0..1000).filter(|_| est_un_moulin("Moulin")).count()
    });
    compte("est_un_moulin_string(n.clone())", || {
        noms.iter()
            .filter(|n| est_un_moulin_string((*n).clone()))
            .count()
    });
    compte("est_un_moulin_string(\"littéral\".to_string())", || {
        (0..1000)
            .filter(|_| est_un_moulin_string("Moulin".to_string()))
            .count()
    });

    println!("-- tranche coupée au milieu d'un caractère");
    let fin = std::hint::black_box(3);
    let _ = &nom[0..fin];
}
