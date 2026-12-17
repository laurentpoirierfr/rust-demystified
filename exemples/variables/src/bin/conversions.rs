//! Les types scalaires : tailles, conversions avec `as` et avec `TryFrom`.

use std::hint::black_box;
use std::mem::size_of;

fn main() {
    println!("-- tailles en octets");
    println!(
        "   u8 {}  i32 {}  u64 {}  usize {}  f64 {}  bool {}  char {}",
        size_of::<u8>(),
        size_of::<i32>(),
        size_of::<u64>(),
        size_of::<usize>(),
        size_of::<f64>(),
        size_of::<bool>(),
        size_of::<char>()
    );
    println!(
        "   (u32, f64) {}  [u32; 3] {}  () {}",
        size_of::<(u32, f64)>(),
        size_of::<[u32; 3]>(),
        size_of::<()>()
    );

    println!("-- conversions avec as : elles n'échouent jamais");
    let quantite: i32 = black_box(300);
    let negatif: i32 = black_box(-1);
    let prix: f64 = black_box(34.99);
    let enorme: f64 = black_box(1e20);
    let rien: f64 = black_box(f64::NAN);
    println!("   300_i32 as u8   = {}", quantite as u8);
    println!("   -1_i32 as u32   = {}", negatif as u32);
    println!("   34.99_f64 as u32 = {}", prix as u32);
    println!("   1e20_f64 as u32 = {}", enorme as u32);
    println!("   NaN as u32      = {}", rien as u32);

    println!("-- conversions avec TryFrom : elles peuvent échouer");
    println!("   u8::try_from(300_i32)  = {:?}", u8::try_from(quantite));
    println!("   u32::try_from(-1_i32)  = {:?}", u32::try_from(negatif));
    println!(
        "   u32::from(200_u8)      = {}",
        u32::from(black_box(200_u8))
    );
}
