//! Un modèle de langage de 0,5 milliard de paramètres, sur le processeur :
//! les jetons, la génération pas à pas, le tirage, et ce que le modèle ne
//! sait pas.

use candle_transformers::generation::Sampling;
use ia::{Generateur, invite};
use tokenizers::{DecodeOptions, EncodeOptions};

const SYSTEME: &str =
    "Tu es l'assistant de la boutique en ligne. Réponds en français, en une ou deux phrases.";

#[tokio::main]
async fn main() -> ia::Resultat<()> {
    let debut = std::time::Instant::now();
    let mut g = Generateur::charger().await?;
    println!(
        "-- {} chargé en {:.1} s (poids en f32 sur le processeur)",
        ia::QWEN,
        debut.elapsed().as_secs_f32()
    );

    println!("-- le texte devient des jetons");
    for texte in ["Moulin à café manuel", "Coffee grinder", "CAF-0042"] {
        let e = g
            .jetons
            .encode(texte, &EncodeOptions::no_specials())
            .wait()?
            .remove(0);
        let morceaux: Vec<String> = e
            .ids()
            .iter()
            .map(|&id| {
                format!(
                    "«{}»",
                    g.jetons
                        .decode(&[id], &DecodeOptions::default())
                        .unwrap_or_default()
                )
            })
            .collect();
        println!("   {texte:<22} {} jetons : {}", e.len(), morceaux.join(" "));
    }

    println!("-- génération gloutonne (toujours le jeton le plus probable)");
    let accroche = invite(
        SYSTEME,
        "Écris une phrase d'accroche pour un moulin à café manuel en bois.",
    );
    for passage in 1..=2 {
        let r = g.generer(&accroche, 80, Sampling::ArgMax, 0)?;
        println!("   passage {passage} : {}", r.texte.trim());
        if passage == 2 {
            println!(
                "   {} jetons lus, {} produits, premier jeton en {} ms, {:.0} jetons par seconde ensuite",
                r.jetons_entree,
                r.jetons_sortie,
                r.premier_jeton.as_millis(),
                (r.jetons_sortie - 1) as f64 / (r.duree - r.premier_jeton).as_secs_f64()
            );
        }
    }

    println!("-- tirage à température 0,8, graines 1 et 2");
    for graine in [1, 2] {
        let tirage = Sampling::All { temperature: 0.8 };
        let r = g.generer(&accroche, 80, tirage, graine)?;
        println!("   graine {graine} : {}", r.texte.trim());
    }

    println!("-- ce que le modèle ne peut pas savoir");
    let question = invite(
        SYSTEME,
        "Quel est le prix du moulin à café CAF-0042 de notre boutique, et combien en reste-t-il en stock ?",
    );
    let r = g.generer(&question, 80, Sampling::ArgMax, 0)?;
    println!("   {}", r.texte.trim());
    let vrai = ia::catalogue()
        .into_iter()
        .find(|p| p.reference == "CAF-0042")
        .unwrap();
    println!(
        "   (catalogue : {} centimes, {} en stock)",
        vrai.prix_centimes, vrai.stock
    );
    Ok(())
}
