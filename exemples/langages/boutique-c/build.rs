//! Régénère include/boutique.h depuis les `extern "C"` de src/lib.rs.

fn main() {
    let dossier = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let config = cbindgen::Config {
        language: cbindgen::Language::C,
        include_guard: Some("BOUTIQUE_H".into()),
        autogen_warning: Some(
            "/* Généré par cbindgen depuis src/lib.rs : ne pas modifier. */".into(),
        ),
        documentation_style: cbindgen::DocumentationStyle::C99,
        ..Default::default()
    };
    cbindgen::Builder::new()
        .with_crate(&dossier)
        .with_config(config)
        .generate()
        .expect("en-tête C")
        .write_to_file(format!("{dossier}/include/boutique.h"));
    println!("cargo:rerun-if-changed=src/lib.rs");
}
