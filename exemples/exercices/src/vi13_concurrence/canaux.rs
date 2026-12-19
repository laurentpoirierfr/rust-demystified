//! VI.13.3 : des préparateurs qui envoient leurs colis par un canal.

use std::sync::mpsc;
use std::thread;

/// Un colis prêt : le numéro de commande et le préparateur.
#[derive(Debug, PartialEq)]
pub struct Colis {
    pub commande: u32,
    pub preparateur: usize,
}

/// Répartit les commandes entre `preparateurs` fils, qui envoient chaque colis
/// prêt au poste d'expédition. Rend les colis, triés par commande.
pub fn preparer(commandes: Vec<u32>, preparateurs: usize) -> Vec<Colis> {
    let (envoi, reception) = mpsc::channel();
    for p in 0..preparateurs {
        let envoi = envoi.clone();
        let mine: Vec<u32> = commandes
            .iter()
            .copied()
            .skip(p)
            .step_by(preparateurs)
            .collect();
        thread::spawn(move || {
            for commande in mine {
                envoi
                    .send(Colis {
                        commande,
                        preparateur: p,
                    })
                    .expect("le poste d'expédition est fermé");
            }
        });
    }
    // Sans ce `drop`, le canal resterait ouvert par l'émetteur d'origine,
    // et la boucle de réception attendrait pour toujours.
    drop(envoi);
    let mut colis: Vec<Colis> = reception.into_iter().collect();
    colis.sort_by_key(|c| c.commande);
    colis
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tout_arrive_une_fois() {
        let colis = preparer((100..110).collect(), 3);
        let numeros: Vec<u32> = colis.iter().map(|c| c.commande).collect();
        assert_eq!(numeros, (100..110).collect::<Vec<_>>());
        // La répartition est fixe : la commande 104 est la cinquième, pour le préparateur 1.
        assert_eq!(
            colis[4],
            Colis {
                commande: 104,
                preparateur: 1
            }
        );
    }
}
