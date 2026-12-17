// En 2024, impl Trait capture aussi ce qu'il n'utilise pas ; use<> le restreint.
fn compteur(prix: &[u32]) -> impl Fn() -> usize {
    let n = prix.len();
    move || n
}

fn main() {
    let mut prix = vec![3490, 200];
    let combien = compteur(&prix);
    prix.push(4900);
    println!("{} au moment de l'appel", combien());
}
