//! Stocker un mot de passe : une empreinte rapide contre une empreinte lente,
//! et un secret qui ne s'affiche pas.

use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::{Algorithm, Argon2, Params, Version};
use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};
use std::time::Instant;

fn main() {
    println!("-- combien d'essais par seconde, sur un cœur ?");
    let debut = Instant::now();
    let n = 2_000_000u32;
    let mut acc = 0u8;
    for i in 0..n {
        acc ^= Sha256::digest(format!("motdepasse{i}").as_bytes())[0];
    }
    std::hint::black_box(acc);
    let sha_par_s = n as f64 / debut.elapsed().as_secs_f64();
    println!(
        "   SHA-256                      {:>12.0} essais/s",
        sha_par_s
    );

    for (nom, m, t) in [
        ("Argon2id 19 Mio, 2 passes", 19 * 1024, 2),
        ("Argon2id 64 Mio, 3 passes", 64 * 1024, 3),
    ] {
        let argon = Argon2::new(
            Algorithm::Argon2id,
            Version::V0x13,
            Params::new(m, t, 1, None).unwrap(),
        );
        let debut = Instant::now();
        let essais = 20;
        for i in 0..essais {
            argon
                .hash_password(format!("motdepasse{i}").as_bytes())
                .unwrap();
        }
        let par_s = essais as f64 / debut.elapsed().as_secs_f64();
        println!(
            "   {nom:<28} {par_s:>12.1} essais/s  ({:.0} ms par empreinte)",
            1000.0 / par_s
        );
        if m == 19 * 1024 {
            let dico = 10_000_000.0;
            println!(
                "   un dictionnaire de 10 millions de mots : {:.0} s en SHA-256, {:.1} jours en Argon2id",
                dico / sha_par_s,
                dico / par_s / 86_400.0
            );
        }
    }

    println!("-- une empreinte Argon2id (format PHC)");
    let argon = Argon2::default();
    let a = argon.hash_password(b"moulin-2026").unwrap().to_string();
    let b = argon.hash_password(b"moulin-2026").unwrap().to_string();
    let parties: Vec<&str> = a.split('$').collect();
    println!(
        "   ${}${}${}$<sel : {} caractères>$<empreinte : {} caractères>",
        parties[1],
        parties[2],
        parties[3],
        parties[4].len(),
        parties[5].len()
    );
    println!(
        "   le même mot de passe deux fois, deux empreintes identiques ? {}",
        a == b
    );
    let enregistree = PasswordHash::new(&a).unwrap();
    for essai in ["moulin-2026", "moulin-2025"] {
        let ok = Argon2::default()
            .verify_password(essai.as_bytes(), &enregistree)
            .is_ok();
        println!("   vérifier {essai:?} : {ok}");
    }

    println!("-- un secret qui ne s'affiche pas");
    let cle = SecretString::from("sk_live_4f9a2c7e1b");
    println!("   {{:?}} : {:?}", cle);
    println!(
        "   longueur, sans l'afficher : {}",
        cle.expose_secret().len()
    );
}
