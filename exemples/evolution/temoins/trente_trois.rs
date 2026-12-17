// Les traits des tableaux, de 0 à 32 éléments seulement avant Rust 1.47.
fn main() {
    let stock_par_jour = [0u32; 33];
    println!("{:?}", stock_par_jour);
}
