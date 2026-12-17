// let else : extraire ou sortir.
fn quantite(ligne: &str) -> u32 {
    let Some((_, n)) = ligne.split_once('×') else {
        return 1;
    };
    let Ok(n) = n.trim().parse() else {
        return 0;
    };
    n
}

fn main() {
    for l in ["Moulin × 2", "Filtres", "Bouilloire × deux"] {
        println!("{:<20} {}", l, quantite(l));
    }
}
