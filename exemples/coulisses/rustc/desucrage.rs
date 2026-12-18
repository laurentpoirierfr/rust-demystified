// Compilé par rustc --emit=mir : ce que devient l'opérateur ?.
use std::num::ParseIntError;

pub fn quantite(texte: &str) -> Result<u32, ParseIntError> {
    let q: u32 = texte.parse()?;
    Ok(q + 1)
}
