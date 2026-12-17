//! Accepté : l'emprunt partagé `premiere` se termine à sa dernière
//! utilisation, avant la modification.
fn main() {
    let mut lignes = vec!["Moulin".to_string()];
    let premiere = &lignes[0];
    println!("première ligne : {premiere}");
    lignes.push("Filtre".to_string());
    println!("{} lignes", lignes.len());
}
