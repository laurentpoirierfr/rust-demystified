//! Place memory.x là où l'éditeur de liens le cherche.

fn main() {
    let sortie = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    std::fs::copy("memory.x", sortie.join("memory.x")).unwrap();
    println!("cargo:rustc-link-search={}", sortie.display());
    println!("cargo:rerun-if-changed=memory.x");
}
