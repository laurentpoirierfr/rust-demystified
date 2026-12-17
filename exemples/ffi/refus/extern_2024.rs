// Refusé en édition 2024 : un bloc extern doit être marqué unsafe.
use std::ffi::c_char;

extern "C" {
    fn strlen(s: *const c_char) -> usize;
}

fn main() {
    let n = unsafe { strlen(c"Moulin".as_ptr()) };
    println!("{n}");
}
