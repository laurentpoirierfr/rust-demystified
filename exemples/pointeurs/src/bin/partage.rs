//! Rc pour partager, RefCell pour modifier ce qui est partagé.

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Produit {
    nom: String,
    stock: u32,
}

fn main() {
    // Un produit présent dans deux catégories : une seule valeur, deux
    // propriétaires.
    let moulin = Rc::new(RefCell::new(Produit {
        nom: "Moulin".into(),
        stock: 3,
    }));
    let cafe = vec![Rc::clone(&moulin)];
    let cadeaux = [Rc::clone(&moulin)];
    println!(
        "-- {} : Rc::strong_count = {}",
        moulin.borrow().nom,
        Rc::strong_count(&moulin)
    );
    println!(
        "   tailles : Produit {} octets, RefCell<Produit> {} octets, Rc<…> {} octets",
        size_of::<Produit>(),
        size_of::<RefCell<Produit>>(),
        size_of::<Rc<RefCell<Produit>>>()
    );

    // Modifier à travers l'un, voir le changement par l'autre.
    cafe[0].borrow_mut().stock -= 1;
    println!(
        "-- vendu depuis « Café » ; vu depuis « Cadeaux » : {:?}",
        cadeaux[0].borrow()
    );

    drop(cafe);
    println!(
        "-- après drop(cafe) : strong_count = {}",
        Rc::strong_count(&moulin)
    );

    // Deux emprunts mutables en même temps : accepté par le compilateur,
    // refusé à l'exécution.
    println!("-- try_borrow_mut pendant un borrow_mut :");
    let garde = moulin.borrow_mut();
    println!("   {:?}", cadeaux[0].try_borrow_mut().map(|_| ()));
    drop(garde);
    println!("-- borrow_mut pendant un borrow :");
    let lecture = moulin.borrow();
    cadeaux[0].borrow_mut().stock -= 1;
    println!("   jamais affiché : {}", lecture.stock);
}
