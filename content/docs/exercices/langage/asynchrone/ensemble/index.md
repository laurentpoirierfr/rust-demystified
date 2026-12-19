---
title: "VI.14.1 La fiche produit en un temps"
weight: 1
---

# VI.14.1 La fiche produit en un temps

*Reprend le chapitre [II.14 La programmation asynchrone](../../../../langage/asynchrone/) · `async fn`, `tokio::join!`, temps simulé*

## L'énoncé

La fiche produit demande le prix (300 ms), le stock (200 ms) et la note des avis (500 ms) à trois services. Écrire `fiche(reference) -> (u64, u32, f32)`, qui les attend ensemble, et `fiche_en_sequence`, qui les attend l'un après l'autre, pour comparer.

## Les tests à faire passer

Ils sont dans [`src/vi14_asynchrone/ensemble.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi14_asynchrone/ensemble.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::Instant;

    // Le temps est simulé (`start_paused`) : les durées sont exactes, et le
    // test ne dort pas vraiment.
    #[tokio::test(start_paused = true)]
    async fn le_plus_long_et_non_la_somme() {
        let debut = Instant::now();
        assert_eq!(fiche("CAF-0042").await, (3490, 7, 4.6));
        assert_eq!(debut.elapsed(), Duration::from_millis(500));

        let debut = Instant::now();
        fiche_en_sequence("CAF-0042").await;
        assert_eq!(debut.elapsed(), Duration::from_millis(1000));
    }
}
```

{{% details title="Un indice" %}}
`tokio::join!(a, b, c)` rend le triplet des résultats quand les trois sont prêts. Dans les tests, `#[tokio::test(start_paused = true)]` simule le temps : `sleep` avance l'horloge sans attendre.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::time::Duration;
use tokio::time::sleep;

async fn prix(reference: &str) -> u64 {
    sleep(Duration::from_millis(300)).await; // le service des prix
    if reference == "CAF-0042" { 3490 } else { 0 }
}

async fn stock(_reference: &str) -> u32 {
    sleep(Duration::from_millis(200)).await; // l'entrepôt
    7
}

async fn note(_reference: &str) -> f32 {
    sleep(Duration::from_millis(500)).await; // les avis clients
    4.6
}

/// Les trois informations de la fiche, attendues ensemble.
pub async fn fiche(reference: &str) -> (u64, u32, f32) {
    tokio::join!(prix(reference), stock(reference), note(reference))
}

/// La même fiche, un appel après l'autre.
pub async fn fiche_en_sequence(reference: &str) -> (u64, u32, f32) {
    (
        prix(reference).await,
        stock(reference).await,
        note(reference).await,
    )
}
```

Un futur ne fait rien tant qu'on ne l'attend pas ; `join!` les fait progresser ensemble sur la même tâche, et la fiche est prête quand le plus lent a répondu : 500 ms, contre 1 000 ms en série. Le temps simulé de tokio rend ces durées exactes et le test instantané : quand toutes les tâches attendent, l'horloge saute à la prochaine échéance. Sans lui, un test qui mesure des durées réelles serait lent et instable sur une machine chargée.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi14_asynchrone::ensemble::
   test vi14_asynchrone::ensemble::tests::le_plus_long_et_non_la_somme ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
