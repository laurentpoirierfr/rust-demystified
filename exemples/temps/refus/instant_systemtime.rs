// Refusé : un Instant (horloge monotone) et un SystemTime (horloge murale)
// ne se mélangent pas.
use std::time::{Instant, SystemTime};

fn main() {
    let debut = Instant::now();
    let fin = SystemTime::now();
    println!("{:?}", fin.duration_since(debut));
}
