//! Les fermetures : ce qu'elles capturent, et comment.

/// Rend une fermeture qui applique une remise : elle emporte `taux`.
fn remise(taux: u32) -> impl Fn(u32) -> u32 {
    move |centimes| centimes - centimes * taux / 100
}

/// Applique une opération à chaque prix : F peut être n'importe quelle
/// fermeture qui se laisse appeler plusieurs fois en modifiant son état.
fn pour_chaque<F: FnMut(u32)>(prix: &[u32], mut operation: F) {
    for &p in prix {
        operation(p);
    }
}

fn main() {
    let prix = [3490, 20, 2450, 790];

    // Fn : lit son environnement.
    let seuil = 1000;
    let cher = |p: &u32| *p > seuil;
    println!(
        "-- Fn : {} produits à plus de 10 €",
        prix.iter().filter(|p| cher(p)).count()
    );

    // FnMut : modifie son environnement.
    let mut total = 0;
    pour_chaque(&prix, |p| total += p);
    println!("-- FnMut : total {total} centimes");

    // FnOnce : consomme ce qu'elle capture.
    let commande = vec!["Moulin".to_string(), "Filtre".to_string()];
    let expedier = move || commande; // rend le vecteur capturé : appelable une fois
    let expedie = expedier();
    println!("-- FnOnce : {expedie:?} expédiés");

    // Une fermeture rendue par une fonction, avec move.
    let soldes = remise(20);
    let noel = remise(10);
    println!(
        "-- remise(20)(3490) = {}, remise(10)(3490) = {}",
        soldes(3490),
        noel(3490)
    );
    println!(
        "-- tailles : fermeture sans capture {} octets, remise(20) {} octets",
        size_of_val(&|| ()),
        size_of_val(&soldes)
    );
}
