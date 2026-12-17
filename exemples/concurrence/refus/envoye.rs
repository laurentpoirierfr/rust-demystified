// Refusé : une commande envoyée dans un canal n'appartient plus à l'envoyeur.
use std::sync::mpsc;

fn main() {
    let (envoi, reception) = mpsc::channel();
    let commande = String::from("Moulin");
    envoi.send(commande).unwrap();
    println!("envoyée : {commande}");
    println!("{}", reception.recv().unwrap());
}
