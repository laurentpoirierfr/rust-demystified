//! Le plus petit service de la boutique : il dit sur quoi il tourne.

use std::env::consts::{ARCH, OS};

fn main() {
    println!("Boutique prête ({ARCH}, {OS})");
}
