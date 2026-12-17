// Refusé : la fermeture rend le vecteur qu'elle a capturé ; on ne peut
// l'appeler qu'une fois.
fn appeler_deux_fois<F: Fn() -> Vec<String>>(f: F) {
    f();
    f();
}

fn main() {
    let commande = vec!["Moulin".to_string()];
    appeler_deux_fois(move || commande);
}
