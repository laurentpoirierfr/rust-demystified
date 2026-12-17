// Refusé : appeler une fonction C sans bloc unsafe.
use std::ffi::c_char;

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
}

fn main() {
    let n = strlen(c"Moulin".as_ptr());
    println!("{n}");
}
