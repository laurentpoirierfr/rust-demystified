//! Importer des catalogues, bons ou mauvais, et dire où ça casse.

use fichiers::{ecrire_catalogue, importer};
use std::fs;
use std::path::Path;

fn main() {
    let dossier = Path::new(&std::env::args().nth(1).expect("dossier")).to_path_buf();
    fs::create_dir_all(&dossier).unwrap();

    let bon = dossier.join("fournisseurs").join("cafe-du-monde.csv");
    fs::create_dir_all(bon.parent().unwrap()).unwrap();
    ecrire_catalogue(&bon, 5).unwrap();
    println!(
        "-- chemin : {}",
        bon.strip_prefix(&dossier).unwrap().display()
    );
    println!(
        "   parent {:?} · nom {:?} · racine {:?} · extension {:?}",
        bon.parent().and_then(|p| p.file_name()),
        bon.file_name(),
        bon.file_stem(),
        bon.extension()
    );
    println!(
        "   sauvegarde : {:?}",
        bon.with_extension("csv.bak").file_name()
    );
    match importer(&bon) {
        Ok(produits) => println!(
            "-- import : {} produits, le premier {:?}",
            produits.len(),
            produits[0]
        ),
        Err(e) => println!("-- import : {e}"),
    }

    let cas: [(&str, &[u8]); 3] = [
        (
            "prix.csv",
            b"reference;libelle;centimes\nREF-1;Moulin;3490\nREF-2;Filtre;0,20\n",
        ),
        (
            "champs.csv",
            b"reference;libelle;centimes\nREF-1;Moulin;3490\nREF-2;Filtre\n",
        ),
        (
            "latin1.csv",
            b"reference;libelle;centimes\nREF-1;Th\xe9i\xe8re;2450\n",
        ),
    ];
    for (nom, contenu) in cas {
        let chemin = dossier.join(nom);
        fs::write(&chemin, contenu).unwrap();
        match importer(&chemin) {
            Ok(p) => println!("-- {nom} : {} produits", p.len()),
            Err(e) => println!(
                "-- {}",
                e.to_string().replace(&*dossier.to_string_lossy(), "…")
            ),
        }
    }
    match importer(&dossier.join("absent.csv")) {
        Ok(_) => {}
        Err(e) => println!(
            "-- {}",
            e.to_string().replace(&*dossier.to_string_lossy(), "…")
        ),
    }
}
