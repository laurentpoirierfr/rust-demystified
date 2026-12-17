// Refusé : un Rc ne donne qu'un accès partagé, donc en lecture.
use std::rc::Rc;

struct Produit {
    stock: u32,
}

fn main() {
    let moulin = Rc::new(Produit { stock: 3 });
    let autre = Rc::clone(&moulin);
    moulin.stock -= 1;
    println!("{}", autre.stock);
}
