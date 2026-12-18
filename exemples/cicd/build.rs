//! Note la cible et le profil de compilation, pour que le binaire puisse les dire.

fn main() {
    println!("cargo:rustc-env=CIBLE={}", std::env::var("TARGET").unwrap());
    println!(
        "cargo:rustc-env=PROFIL={}",
        std::env::var("PROFILE").unwrap()
    );
}
