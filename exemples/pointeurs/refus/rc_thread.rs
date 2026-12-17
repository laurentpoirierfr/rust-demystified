// Refusé : Rc compte sans opérations atomiques ; il ne passe pas d'un thread
// à l'autre.
use std::rc::Rc;
use std::thread;

fn main() {
    let catalogue = Rc::new(vec!["Moulin", "Filtre"]);
    let copie = Rc::clone(&catalogue);
    thread::spawn(move || println!("{}", copie.len())).join().unwrap();
}
