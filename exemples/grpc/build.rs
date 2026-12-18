//! Compile le contrat .proto en Rust. protox est un compilateur protobuf écrit
//! en Rust : pas besoin d'installer protoc.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let descripteurs = protox::compile(["boutique/stock/v1/stock.proto"], ["proto"])?;
    tonic_prost_build::configure()
        .type_attribute(".", "#[derive(serde::Serialize)]")
        .compile_fds(descripteurs)?;
    println!("cargo:rerun-if-changed=proto");
    Ok(())
}
