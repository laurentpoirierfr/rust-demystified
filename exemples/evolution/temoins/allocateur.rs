// L'API des allocateurs, stable depuis Rust 1.100 : choisir l'allocateur d'une collection.
use std::alloc::{Allocator, Layout, System};
fn main() {
    let b = Box::new_in(3490u32, System);
    let mut v: Vec<u32, System> = Vec::with_capacity_in(4, System);
    v.push(*b);
    let p = System.allocate(Layout::new::<u64>()).unwrap();
    println!("{:?} {}", v, p.len());
    unsafe { System.deallocate(p.cast(), Layout::new::<u64>()) };
}
