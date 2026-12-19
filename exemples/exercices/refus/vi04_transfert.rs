// VI.4.3, le code de départ.
fn transferer(stocks: &mut [u32], de: usize, vers: usize, quantite: u32) {
    let source = &mut stocks[de];
    let cible = &mut stocks[vers];
    *source -= quantite;
    *cible += quantite;
}

fn main() {
    let mut stocks = [10, 2, 0];
    transferer(&mut stocks, 0, 2, 4);
    println!("{stocks:?}");
}
