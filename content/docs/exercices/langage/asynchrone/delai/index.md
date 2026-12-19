---
title: "VI.14.2 Le paiement trop lent"
weight: 2
---

# VI.14.2 Le paiement trop lent

*Reprend le chapitre [II.14 La programmation asynchrone](../../../../langage/asynchrone/) · `timeout`, `?` sur un résultat imbriqué*

## L'énoncé

Le prestataire de paiement répond parfois en trente secondes. Écrire `payer(montant, latence) -> Result<String, ErreurPaiement>`, qui abandonne après deux secondes avec `ErreurPaiement::DelaiDepasse`, et rend sinon la réponse du prestataire, acceptée ou refusée.

## Les tests à faire passer

Ils sont dans [`src/vi14_asynchrone/delai.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi14_asynchrone/delai.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::Instant;

    #[tokio::test(start_paused = true)]
    async fn dans_les_temps() {
        assert_eq!(
            payer(3490, Duration::from_millis(800)).await,
            Ok("AUT-3490".into())
        );
        assert_eq!(
            payer(0, Duration::from_millis(800)).await,
            Err(ErreurPaiement::Refuse)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn trop_lent() {
        let debut = Instant::now();
        assert_eq!(
            payer(3490, Duration::from_secs(30)).await,
            Err(ErreurPaiement::DelaiDepasse)
        );
        // On a attendu deux secondes, pas trente.
        assert_eq!(debut.elapsed(), Duration::from_secs(2));
    }
}
```

{{% details title="Un indice" %}}
`timeout(durée, futur).await` rend `Result<T, Elapsed>`, où `T` est ici lui-même un `Result`. `map_err` puis `?` traite le premier niveau ; le second est la valeur rendue.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::time::Duration;
use tokio::time::{sleep, timeout};

/// Pourquoi le paiement n'a pas abouti.
#[derive(Debug, PartialEq)]
pub enum ErreurPaiement {
    Refuse,
    DelaiDepasse,
}

/// Le prestataire de paiement : il répond en `latence`, et refuse les montants nuls.
async fn prestataire(montant_centimes: u64, latence: Duration) -> Result<String, ErreurPaiement> {
    sleep(latence).await;
    if montant_centimes == 0 {
        Err(ErreurPaiement::Refuse)
    } else {
        Ok(format!("AUT-{montant_centimes}"))
    }
}

/// Le paiement, abandonné s'il ne répond pas en deux secondes.
pub async fn payer(montant_centimes: u64, latence: Duration) -> Result<String, ErreurPaiement> {
    timeout(
        Duration::from_secs(2),
        prestataire(montant_centimes, latence),
    )
    .await
    .map_err(|_| ErreurPaiement::DelaiDepasse)?
}
```

`timeout` attend le futur ou l'échéance, le premier des deux ; à l'échéance, le futur du prestataire est abandonné (*dropped*), et l'attente cesse. Le test le vérifie : deux secondes simulées se sont écoulées, pas trente. Les deux niveaux de `Result` ont deux sens : le délai, traduit en `DelaiDepasse` et propagé par `?`, et la réponse du prestataire, rendue telle quelle. Abandonner un futur n'annule pas ce que le prestataire a déjà commencé chez lui : en vrai, il faut une clé d'idempotence pour retenter sans débiter deux fois.

Sortie du script [`demo.sh`](../ensemble/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi14_asynchrone::delai::
   test vi14_asynchrone::delai::tests::dans_les_temps ... ok
   test vi14_asynchrone::delai::tests::trop_lent ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
