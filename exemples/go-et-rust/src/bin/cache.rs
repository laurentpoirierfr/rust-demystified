//! Un cache de paniers : un million d'entrées, dix millions d'opérations.
//! Chaque opération lit un panier, ou le crée en évinçant le plus ancien.
//! La durée de chaque opération est mesurée ; on affiche ses percentiles.

use go_et_rust::Hasard;
use std::collections::{HashMap, VecDeque};
use std::time::Instant;

const CAPACITE: usize = 1_000_000;
const CLIENTS: u64 = 2_000_000;
const OPERATIONS: usize = 10_000_000;

struct Panier {
    lignes: Vec<u64>,
}

fn main() {
    let mut h = Hasard::new(7);
    let mut cache: HashMap<u64, Panier> = HashMap::with_capacity(CAPACITE + 1);
    let mut ordre: VecDeque<u64> = VecDeque::with_capacity(CAPACITE + 1);
    let mut durees: Vec<u32> = Vec::with_capacity(OPERATIONS);
    let (mut trouves, mut somme) = (0_u64, 0_u64);

    for _ in 0..OPERATIONS {
        let client = h.sous(CLIENTS);
        let debut = Instant::now();
        if let Some(p) = cache.get(&client) {
            trouves += 1;
            somme += p.lignes.iter().sum::<u64>();
        } else {
            let lignes = (0..4).map(|i| client + i).collect();
            cache.insert(client, Panier { lignes });
            ordre.push_back(client);
            if cache.len() > CAPACITE {
                let ancien = ordre.pop_front().unwrap();
                cache.remove(&ancien);
            }
        }
        durees.push(debut.elapsed().as_nanos() as u32);
    }

    println!("trouvés : {trouves} sur {OPERATIONS}, contrôle : {somme}");
    durees.sort_unstable();
    let pc = |p: f64| durees[((durees.len() as f64 * p) as usize).min(durees.len() - 1)];
    println!(
        "latence (ns) : p50 {}  p99 {}  p99.9 {}  p99.99 {}  max {}",
        pc(0.50),
        pc(0.99),
        pc(0.999),
        pc(0.9999),
        durees[durees.len() - 1]
    );
}
