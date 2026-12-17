// Accepté avec un avertissement : la chaîne n'est jamais consommée, le stock
// n'est jamais décrémenté.
fn main() {
    let mut stock = [3, 5, 1];
    stock.iter_mut().map(|s| *s -= 1);
    println!("{stock:?}");
}
