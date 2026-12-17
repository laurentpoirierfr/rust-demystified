// La portée des temporaires d'un `if let` : jusqu'à la fin du `else` en 2021,
// jusqu'à la fin du `if` en 2024.
use std::sync::Mutex;

fn main() {
    let stock: Mutex<Option<u32>> = Mutex::new(None);
    if let Some(n) = *stock.lock().unwrap() {
        println!("{} en stock", n);
    } else {
        // Réapprovisionner : il faut reprendre le verrou.
        match stock.try_lock() {
            Ok(mut s) => {
                *s = Some(10);
                println!("réapprovisionné : verrou obtenu");
            }
            Err(_) => println!("verrou encore tenu : un lock() ici bloquerait pour toujours"),
        }
    }    println!("fin de la commande");
}
