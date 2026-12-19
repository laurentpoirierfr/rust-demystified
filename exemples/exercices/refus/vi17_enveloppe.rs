// VI.17.1, le code de départ : get_unchecked hors d'un bloc unsafe.
fn total_fenetre(ventes: &[u64], debut: usize, n: usize) -> u64 {
    (debut..debut + n).map(|i| *ventes.get_unchecked(i)).sum()
}

fn main() {
    println!("{}", total_fenetre(&[120, 340, 90], 0, 3));
}
