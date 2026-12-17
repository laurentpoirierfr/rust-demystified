// Refusé : une liaison sans `mut` ne change pas de valeur.
fn main() {
    let stock = 1;
    println!("stock : {stock}");
    stock = stock - 1;
    println!("stock : {stock}");
}
