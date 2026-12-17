//! Un outil d'exploitation de la boutique, en ligne de commande, avec clap.

use clap::{Parser, Subcommand, ValueEnum};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use std::path::PathBuf;
use uuid::{Builder, Uuid};

/// Outils d'exploitation de la boutique.
#[derive(Parser)]
#[command(name = "boutique", version)]
struct Cli {
    /// Plus de détails (-v, -vv)
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    verbeux: u8,
    #[command(subcommand)]
    commande: Commande,
}

#[derive(Subcommand)]
enum Commande {
    /// Importe un catalogue
    Importer {
        /// Le fichier à importer
        fichier: PathBuf,
        /// Vérifie sans rien écrire
        #[arg(long)]
        essai: bool,
        #[arg(long, value_enum, default_value_t = Format::Csv)]
        format: Format,
    },
    /// Crée des identifiants de commande
    Identifiants {
        /// Combien
        #[arg(short, default_value_t = 3, value_parser = clap::value_parser!(u32).range(1..=100))]
        n: u32,
        /// Version 7 (ordonnée dans le temps) plutôt que 4 (aléatoire)
        #[arg(long)]
        v7: bool,
        /// Graine du hasard, pour une sortie reproductible
        #[arg(long)]
        graine: Option<u64>,
    },
}

#[derive(Clone, Copy, ValueEnum, Debug)]
enum Format {
    Csv,
    Json,
}

fn main() {
    let cli = Cli::parse();
    match cli.commande {
        Commande::Importer {
            fichier,
            essai,
            format,
        } => {
            println!(
                "import de {} ({format:?}){}, verbosité {}",
                fichier.display(),
                if essai { ", à blanc" } else { "" },
                cli.verbeux
            );
        }
        Commande::Identifiants { n, v7, graine } => {
            let mut rng = StdRng::seed_from_u64(graine.unwrap_or(0));
            // 1er mai 2026 à 12 h UTC, puis une commande par milliseconde.
            let debut_ms = 1_777_636_800_000_u64;
            let mut ids: Vec<(u64, Uuid)> = (1..=n as u64)
                .map(|numero| {
                    let mut octets = [0u8; 16];
                    rng.fill(&mut octets);
                    let id = if v7 {
                        let aleatoire: [u8; 10] = octets[..10].try_into().unwrap();
                        Builder::from_unix_timestamp_millis(debut_ms + numero, &aleatoire)
                            .into_uuid()
                    } else {
                        Builder::from_random_bytes(octets).into_uuid()
                    };
                    (numero, id)
                })
                .collect();
            for (numero, id) in &ids {
                println!("   n°{numero} {id} (version {})", id.get_version_num());
            }
            ids.sort_by_key(|&(_, id)| id);
            let ordre: Vec<u64> = ids.iter().map(|&(numero, _)| numero).collect();
            println!("   triés : n°{ordre:?}");
        }
    }
}
