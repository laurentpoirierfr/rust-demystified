//! Le programme de commande en ligne : anyhow pour remonter l'erreur jusqu'à
//! main, avec du contexte à chaque étape.
//!
//!     application RÉFÉRENCE QUANTITÉ CARTE

use anyhow::{Context, Result};
use erreurs::{catalogue, commander};

fn main() -> Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [reference, quantite, carte] = arguments.as_slice() else {
        anyhow::bail!("usage : application RÉFÉRENCE QUANTITÉ CARTE");
    };
    let recu = commander(&catalogue(), reference, quantite, carte)
        .with_context(|| format!("impossible de commander {quantite} × {reference}"))?;
    println!(
        "accepté : {} × {}, {}",
        recu.quantite, recu.produit, recu.paiement
    );
    Ok(())
}
