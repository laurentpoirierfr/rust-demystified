// VI.7.1, le code de départ : l'erreur de l'import est ignorée.
#![deny(unused_must_use)]

fn importer_prix(texte: &str) -> Result<u64, String> {
    texte.trim().parse().map_err(|_| format!("prix illisible : {texte:?}"))
}

fn main() {
    importer_prix("trente");
    println!("import terminé");
}
