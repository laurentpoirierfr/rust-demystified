//! Charge le module des promotions dans wasmtime, l'appelle, et montre ce que
//! le bac à sable empêche.
//!   wasm-hote <promotions.wasm>

use std::time::Instant;
use wasmtime::{Config, Engine, Instance, Module, Store, StoreLimits, StoreLimitsBuilder};

struct Etat {
    limites: StoreLimits,
}

fn main() -> wasmtime::Result<()> {
    let chemin = std::env::args()
        .nth(1)
        .expect("usage : wasm-hote <promotions.wasm>");
    let mut config = Config::new();
    config.consume_fuel(true);
    let moteur = Engine::new(&config)?;
    let debut = Instant::now();
    let module = Module::from_file(&moteur, &chemin)?;
    println!(
        "-- module chargé et compilé en {} ms",
        debut.elapsed().as_millis()
    );
    let imports: Vec<String> = module
        .imports()
        .map(|i| format!("{}::{}", i.module(), i.name()))
        .collect();
    let exports: Vec<&str> = module.exports().map(|e| e.name()).collect();
    println!("   importe : {imports:?}");
    println!("   exporte : {exports:?}");

    let nouveau = || -> wasmtime::Result<(Store<Etat>, Instance)> {
        let limites = StoreLimitsBuilder::new()
            .memory_size(16 << 20)
            .trap_on_grow_failure(true)
            .build();
        let mut store = Store::new(&moteur, Etat { limites });
        store.limiter(|e| &mut e.limites);
        store.set_fuel(10_000_000)?;
        let instance = Instance::new(&mut store, &module, &[])?;
        Ok((store, instance))
    };

    println!("-- remise_volume, appelée par la boutique");
    let (mut store, instance) = nouveau()?;
    let regle = instance.get_typed_func::<(u64, u32), u64>(&mut store, "remise_volume")?;
    for quantite in [3, 10, 60] {
        let r = regle.call(&mut store, (3490, quantite))?;
        println!(
            "   {quantite:>2} × 3490 centimes : remise {r} centimes (natif : {})",
            promotions::remise(3490, quantite)
        );
    }

    // Pour la mesure, du carburant à volonté sur cette instance.
    store.set_fuel(u64::MAX)?;
    let n = 1_000_000;
    let debut = Instant::now();
    let mut somme = 0;
    for i in 0..n {
        somme += regle.call(&mut store, (3490, i % 100))?;
    }
    let wasm = debut.elapsed().as_nanos() as f64 / n as f64;
    let debut = Instant::now();
    let mut somme_native = 0;
    for i in 0..n {
        somme_native +=
            promotions::remise(std::hint::black_box(3490), std::hint::black_box(i % 100));
    }
    let natif = debut.elapsed().as_nanos() as f64 / n as f64;
    assert_eq!(somme, somme_native);
    println!(
        "-- 1 million d'appels : {wasm:.0} ns par appel en WebAssembly, {natif:.1} ns en natif"
    );

    println!("-- les règles boguées, chacune dans sa propre instance");
    for nom in ["remise_boucle", "remise_memoire", "remise_panique"] {
        let (mut store, instance) = nouveau()?;
        let regle = instance.get_typed_func::<(u64, u32), u64>(&mut store, nom)?;
        let debut = Instant::now();
        match regle.call(&mut store, (3490, 3)) {
            Ok(r) => println!("   {nom:<15} → {r}"),
            Err(e) => {
                let cause = e
                    .downcast_ref::<wasmtime::Trap>()
                    .map_or_else(|| e.root_cause().to_string(), |t| t.to_string());
                println!(
                    "   {nom:<15} → arrêtée après {} ms : {cause}",
                    debut.elapsed().as_millis()
                );
            }
        }
    }
    println!(
        "-- la boutique continue : remise_volume(3490, 10) = {}",
        regle.call(&mut store, (3490, 10))?
    );
    Ok(())
}
