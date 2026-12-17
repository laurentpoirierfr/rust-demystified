// Refusé : `?` dans une fonction qui ne rend pas de Result.
fn main() {
    let quantite: u32 = "dix".parse()?;
    println!("{quantite}");
}
