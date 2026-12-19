// VI.9.1, le code de départ : T sans contrainte.
fn le_plus_petit<T>(valeurs: &[T]) -> Option<&T> {
    let mut min = valeurs.first()?;
    for v in valeurs {
        if v < min {
            min = v;
        }
    }
    Some(min)
}

fn main() {
    println!("{:?}", le_plus_petit(&[3490, 890, 4590]));
}
