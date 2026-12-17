//! Quatre défauts de code unsafe : ils compilent, ils semblent marcher.
//!
//!     defauts pointeur | bornes | alias | sans-verification

fn pointeur_perime() {
    let mut stock = vec![3490_u32, 790, 2450];
    let premier = stock.as_ptr();
    stock.push(20); // peut déplacer le tableau : `premier` pointe dans le vide
    let lu = unsafe { *premier };
    println!("   lu {lu} par un pointeur pris avant push");
}

fn hors_bornes() {
    let stock = [3490_u32, 790, 2450];
    let lu = unsafe { *stock.as_ptr().add(3) };
    println!("   lu {lu} à la position 3 d'un tableau de 3");
}

fn sans_verification() {
    let stock = [3490_u32, 790, 2450];
    let lu = unsafe { *stock.get_unchecked(3) };
    println!("   lu {lu} par get_unchecked(3) sur un tableau de 3");
}

fn deux_mut() {
    let mut stock = 1_i32;
    let p = &mut stock as *mut i32;
    let a = unsafe { &mut *p };
    let b = unsafe { &mut *p }; // deux &mut vers la même valeur
    *a -= 1;
    *b -= 1;
    println!("   stock {stock} après deux ventes par deux &mut");
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("pointeur") => pointeur_perime(),
        Some("bornes") => hors_bornes(),
        Some("alias") => deux_mut(),
        Some("sans-verification") => sans_verification(),
        _ => println!("   usage : defauts pointeur | bornes | alias | sans-verification"),
    }
}
