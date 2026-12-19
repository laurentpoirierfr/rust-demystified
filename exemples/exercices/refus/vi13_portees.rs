// VI.13.1, le code de départ : thread::spawn sur un emprunt.
use std::thread;

fn total_parallele(ventes: &[u64]) -> u64 {
    let (gauche, droite) = ventes.split_at(ventes.len() / 2);
    let t = thread::spawn(|| gauche.iter().sum::<u64>());
    let d: u64 = droite.iter().sum();
    t.join().unwrap() + d
}

fn main() {
    println!("{}", total_parallele(&[3490, 890, 4590]));
}
