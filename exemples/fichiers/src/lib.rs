//! Chapitre III.2 : importer le catalogue d'un fournisseur.

use std::fmt;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

/// Une ligne du catalogue : référence;libellé;prix en centimes.
#[derive(Debug, Clone, PartialEq)]
pub struct Produit {
    pub reference: String,
    pub libelle: String,
    pub centimes: u32,
}

/// Ce qui peut mal tourner pendant un import, avec le fichier et la ligne.
#[derive(Debug)]
pub enum ErreurImport {
    Ouverture {
        chemin: PathBuf,
        source: io::Error,
    },
    Lecture {
        chemin: PathBuf,
        ligne: usize,
        source: io::Error,
    },
    Format {
        chemin: PathBuf,
        ligne: usize,
        contenu: String,
        motif: &'static str,
    },
}

impl fmt::Display for ErreurImport {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErreurImport::Ouverture { chemin, source } => {
                write!(f, "{} : ouverture impossible : {source}", chemin.display())
            }
            ErreurImport::Lecture {
                chemin,
                ligne,
                source,
            } => {
                write!(
                    f,
                    "{}:{ligne} : lecture impossible : {source}",
                    chemin.display()
                )
            }
            ErreurImport::Format {
                chemin,
                ligne,
                contenu,
                motif,
            } => {
                write!(f, "{}:{ligne} : {motif} : {contenu:?}", chemin.display())
            }
        }
    }
}

impl std::error::Error for ErreurImport {}

/// Analyse une ligne `REF;libellé;centimes`.
pub fn analyser(ligne: &str) -> Result<Produit, &'static str> {
    let mut champs = ligne.split(';');
    let (Some(reference), Some(libelle), Some(prix), None) =
        (champs.next(), champs.next(), champs.next(), champs.next())
    else {
        return Err("3 champs attendus");
    };
    let centimes = prix.trim().parse().map_err(|_| "prix invalide")?;
    Ok(Produit {
        reference: reference.to_string(),
        libelle: libelle.to_string(),
        centimes,
    })
}

/// Importe un fichier ligne à ligne, en réutilisant le même tampon.
pub fn importer(chemin: &Path) -> Result<Vec<Produit>, ErreurImport> {
    let fichier = File::open(chemin).map_err(|source| ErreurImport::Ouverture {
        chemin: chemin.to_path_buf(),
        source,
    })?;
    let mut lecteur = BufReader::new(fichier);
    let mut tampon = String::new();
    let mut produits = Vec::new();
    let mut numero = 0;
    loop {
        tampon.clear();
        numero += 1;
        let lus = lecteur
            .read_line(&mut tampon)
            .map_err(|source| ErreurImport::Lecture {
                chemin: chemin.to_path_buf(),
                ligne: numero,
                source,
            })?;
        if lus == 0 {
            break;
        }
        let ligne = tampon.trim_end_matches(['\n', '\r']);
        if numero == 1 && ligne.starts_with("reference;") {
            continue; // l'en-tête
        }
        let produit = analyser(ligne).map_err(|motif| ErreurImport::Format {
            chemin: chemin.to_path_buf(),
            ligne: numero,
            contenu: ligne.to_string(),
            motif,
        })?;
        produits.push(produit);
    }
    Ok(produits)
}

/// Écrit un catalogue de `n` produits, avec un en-tête.
pub fn ecrire_catalogue(chemin: &Path, n: usize) -> io::Result<()> {
    let mut sortie = BufWriter::new(File::create(chemin)?);
    writeln!(sortie, "reference;libelle;centimes")?;
    for i in 0..n {
        writeln!(sortie, "REF-{i:07};Produit n°{i};{}", 100 + i * 7 % 9900)?;
    }
    sortie.flush()
}

/// Lit la mémoire résidente maximale du processus, en Kio (Linux).
pub fn memoire_max_kio() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmHWM:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|n| n.parse().ok())
        })
        .unwrap_or(0)
}
