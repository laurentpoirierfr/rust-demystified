// Refusé par le compilateur : deux fils d'exécution décrémentent le même
// stock sans protection.

use std::thread;

fn main() {
    let mut stock: u32 = 1;
    thread::scope(|s| {
        s.spawn(|| stock -= 1);
        s.spawn(|| stock -= 1);
    });
    println!("stock restant : {stock}");
}
