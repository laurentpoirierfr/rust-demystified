//! Compile la bibliothèque C de taxes et la lie au paquet.

fn main() {
    println!("cargo::rerun-if-changed=c/taxes.c");
    println!("cargo::rerun-if-changed=c/taxes.h");
    cc::Build::new()
        .file("c/taxes.c")
        .warnings(true)
        .compile("taxes");
}
