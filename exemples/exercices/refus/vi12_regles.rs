// VI.12.1, le code de départ : une règle qui contient des règles.
enum Regle {
    MontantMin(u64),
    Et(Regle, Regle),
}

fn main() {
    let r = Regle::Et(Regle::MontantMin(5000), Regle::MontantMin(3000));
    if let Regle::Et(..) = r {
        println!("composée");
    }
}
