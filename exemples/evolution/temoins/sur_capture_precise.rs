// use<> : ne capturer aucune durée de vie (Rust 1.82).
fn compteur(prix: &[u32]) -> impl Fn() -> usize + use<> {
    let n = prix.len();
    move || n
}

fn main() {
    let mut prix = vec![3490, 200];
    let combien = compteur(&prix);
    prix.push(4900);
    println!("{} au moment de l'appel", combien());
}
