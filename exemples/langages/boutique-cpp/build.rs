//! Génère le code de liaison des deux côtés, et compile le C++.

fn main() {
    cxx_build::bridge("src/main.rs")
        .file("cpp/tarifs.cc")
        .std("c++17")
        .compile("tarifs");
    println!("cargo:rerun-if-changed=src/main.rs");
    println!("cargo:rerun-if-changed=cpp/tarifs.cc");
    println!("cargo:rerun-if-changed=cpp/tarifs.h");
}
