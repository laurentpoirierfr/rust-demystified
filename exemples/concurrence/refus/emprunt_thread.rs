// Refusé : spawn emprunte une variable de main, qui pourrait disparaître
// avant la fin du thread.
use std::thread;

fn main() {
    let commandes = vec![3490, 790, 2450];
    let t = thread::spawn(|| commandes.iter().sum::<u32>());
    println!("{}", t.join().unwrap());
}
