// Refusé : un type qui se contient lui-même a une taille infinie.
enum Regle {
    Remise(u32),
    Cumul(Regle, Regle),
}

fn main() {
    let _ = Regle::Remise(10);
}
