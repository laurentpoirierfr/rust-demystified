//! Chercher dans le catalogue par le sens, et non par les mots : chaque
//! description devient un vecteur, la question aussi, et on trie par
//! similarité. Trois tailles du même modèle, sur des questions dont on
//! connaît la bonne réponse.

use std::time::Instant;

use ia::{Plongeur, catalogue, similarite};

/// Une question, et le produit qu'un vendeur aurait proposé.
const QUESTIONS: [(&str, &str); 6] = [
    ("de quoi moudre mon café le matin", "CAF-0042"),
    ("un cadeau pour quelqu'un qui aime le thé", "THE-0007"),
    (
        "pour cultiver des herbes aromatiques sur mon balcon",
        "JAR-0084",
    ),
    ("se tenir au chaud sur le canapé", "MAI-0247"),
    ("peser la farine pour un gâteau", "CUI-0350"),
    ("préparer un café filtre sans machine", "CAF-0108"),
];

#[tokio::main]
async fn main() -> ia::Resultat<()> {
    let produits = catalogue();
    let mots_seuls = QUESTIONS
        .iter()
        .filter(|(question, attendu)| {
            // La recherche par mots : le produit attendu contient-il un mot
            // de la question (de plus de quatre lettres) ?
            let p = produits.iter().find(|p| p.reference == *attendu).unwrap();
            let texte = format!("{} {}", p.nom, p.description).to_lowercase();
            question
                .split_whitespace()
                .any(|m| m.chars().count() > 4 && texte.contains(m))
        })
        .count();
    println!(
        "-- recherche par mots : {mots_seuls} produits attendus sur {} trouvés",
        QUESTIONS.len()
    );

    for depot in ia::E5 {
        let debut = Instant::now();
        let p = Plongeur::charger(depot).await?;
        let chargement = debut.elapsed();
        // Le modèle e5 distingue les questions (« query: ») des textes (« passage: »).
        let debut = Instant::now();
        let mut index = Vec::new();
        for produit in &produits {
            index.push(p.plonger(&format!(
                "passage: {} : {}",
                produit.nom, produit.description
            ))?);
        }
        let plongement = debut.elapsed();
        println!(
            "-- {depot} : {} nombres, chargé en {:.1} s, 12 produits plongés en {} ms",
            index[0].len(),
            chargement.as_secs_f32(),
            plongement.as_millis()
        );
        let mut premiers = 0;
        for (question, attendu) in QUESTIONS {
            let q = p.plonger(&format!("query: {question}"))?;
            let mut scores: Vec<(f32, usize)> = index
                .iter()
                .enumerate()
                .map(|(i, v)| (similarite(&q, v), i))
                .collect();
            scores.sort_by(|a, b| b.0.total_cmp(&a.0));
            let rang = scores
                .iter()
                .position(|&(_, i)| produits[i].reference == attendu)
                .unwrap()
                + 1;
            let (score, i) = scores[0];
            if rang == 1 {
                premiers += 1;
            }
            let marque = if rang == 1 {
                "✓".to_string()
            } else {
                format!("✗ attendu {attendu} au rang {rang}")
            };
            println!(
                "   {question:<52} → {score:.3} {:<26} {marque}",
                produits[i].nom
            );
        }
        println!(
            "   produit attendu en tête : {premiers} sur {}",
            QUESTIONS.len()
        );
    }
    Ok(())
}
