// Refusé : un fil d'exécution lancé par thread::spawn peut survivre à la
// fonction ; il ne peut pas emprunter ses variables.
use std::thread;

fn main() {
    let commande = vec!["Moulin".to_string()];
    let fil = thread::spawn(|| {
        println!("préparation de {} lignes", commande.len());
    });
    fil.join().unwrap();
}
