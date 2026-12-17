// Refusé : un Arc se partage en lecture ; pour écrire, il faut un verrou.
use std::sync::Arc;
use std::thread;

fn main() {
    let stock = Arc::new(1_i64);
    let copie = Arc::clone(&stock);
    thread::spawn(move || {
        *copie -= 1;
    })
    .join()
    .unwrap();
    println!("{stock}");
}
