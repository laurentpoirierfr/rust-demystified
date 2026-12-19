//! VI.24.2 : le contexte d'une commande, porté par un span.

use tracing::{info, instrument};

fn reserver_stock(reference: &str) {
    info!(reference, "stock réservé");
}

/// Tous les événements émis pendant le traitement portent le numéro de commande,
/// sans le répéter dans chaque appel.
#[instrument(skip(references), fields(lignes = references.len()))]
pub fn traiter(numero_commande: u32, references: &[&str]) {
    for r in references {
        reserver_stock(r);
    }
    info!("commande prête");
}

#[cfg(test)]
mod tests {
    use super::traiter;
    use crate::vi24_traces::capture::en_texte;

    #[test]
    fn le_contexte_suit() {
        let texte = en_texte(|| traiter(1042, &["CAF-0042", "THE-0007"]));
        let lignes: Vec<&str> = texte.lines().collect();
        assert_eq!(lignes.len(), 3);
        assert!(
            lignes
                .iter()
                .all(|l| l.contains("traiter{numero_commande=1042 lignes=2}"))
        );
        assert!(lignes[1].ends_with("stock réservé reference=\"THE-0007\""));
    }
}
