// Refusé : comparer deux T sans dire que T est comparable.
fn plus_grand<T>(a: T, b: T) -> T {
    if a >= b { a } else { b }
}

fn main() {
    println!("{}", plus_grand(3490, 2450));
}
