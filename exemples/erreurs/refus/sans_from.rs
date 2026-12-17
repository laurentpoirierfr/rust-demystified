// Refusé : `?` ne sait pas convertir l'erreur de lecture en ErreurCommande.
#[derive(Debug)]
enum ErreurCommande {
    ProduitInconnu(String),
}

fn lire_quantite(texte: &str) -> Result<u32, ErreurCommande> {
    let quantite = texte.parse::<u32>()?;
    Ok(quantite)
}

fn main() {
    println!("{:?}", lire_quantite("dix"));
}
