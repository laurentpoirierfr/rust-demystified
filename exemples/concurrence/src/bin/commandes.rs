//! Un canal : trois caisses envoient leurs commandes à un seul préparateur.

use std::sync::mpsc;
use std::thread;

#[derive(Debug)]
struct Commande {
    caisse: u32,
    numero: u32,
    centimes: u32,
}

fn main() {
    let (envoi, reception) = mpsc::channel::<Commande>();

    let caisses: Vec<_> = (1..=3)
        .map(|caisse| {
            let envoi = envoi.clone();
            thread::spawn(move || {
                for numero in 1..=4 {
                    let commande = Commande {
                        caisse,
                        numero,
                        centimes: 1000 * caisse + numero,
                    };
                    envoi.send(commande).unwrap();
                    // Après send, la commande appartient au préparateur.
                }
            })
        })
        .collect();
    drop(envoi); // sinon le canal resterait ouvert, et le préparateur attendrait

    let preparateur = thread::spawn(move || {
        let mut par_caisse = [0_u32; 4];
        let mut total = 0;
        for commande in reception {
            par_caisse[commande.caisse as usize] += 1;
            total += commande.centimes;
            let _ = commande.numero;
        }
        (par_caisse, total)
    });

    for c in caisses {
        c.join().unwrap();
    }
    let (par_caisse, total) = preparateur.join().unwrap();
    println!("-- commandes reçues par caisse : {:?}", &par_caisse[1..]);
    println!("-- total : {total} centimes");

    // Un canal borné : l'envoi attend quand le tampon est plein.
    let (envoi, reception) = mpsc::sync_channel::<u32>(2);
    let producteur = thread::spawn(move || {
        for i in 1..=5 {
            envoi.send(i).unwrap();
        }
    });
    let recus: Vec<u32> = reception.iter().collect();
    producteur.join().unwrap();
    println!("-- canal borné à 2 : reçus {recus:?}");
}
