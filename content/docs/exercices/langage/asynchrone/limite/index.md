---
title: "VI.14.3 Trois requêtes à la fois"
weight: 3
---

# VI.14.3 Trois requêtes à la fois

*Reprend le chapitre [II.14 La programmation asynchrone](../../../../langage/asynchrone/) · `JoinSet`, `Semaphore`, futur non `Send`*

## L'énoncé

Le fournisseur accepte au plus trois requêtes simultanées. Compter les requêtes en cours avec un `std::sync::Mutex` tenu pendant l'appel est refusé par `tokio::spawn`, simulé ici par une fonction `lancer` qui exige, comme lui, un futur `Send` :

```text
-- rustc --edition 2024 refus/vi14_limite.rs
error: future cannot be sent between threads safely
  --> refus/vi14_limite.rs:13:5
   |
13 | /     lancer(async {
14 | |         let mut n = EN_COURS.lock().unwrap();
15 | |         *n += 1;
16 | |         appel_fournisseur().await;
17 | |         *n -= 1;
18 | |     });
   | |______^ future created by async block is not `Send`
   |
   = help: within `{async block@refus/vi14_limite.rs:13:12: 13:17}`, the trait `Send` is not implemented for `std::sync::MutexGuard<'_, usize>`
note: future is not `Send` as this value is used across an await
  --> refus/vi14_limite.rs:16:29
   |
14 |         let mut n = EN_COURS.lock().unwrap();
   |             ----- has type `std::sync::MutexGuard<'_, usize>` which is not `Send`
15 |         *n += 1;
16 |         appel_fournisseur().await;
   |                             ^^^^^ await occurs here, with `mut n` maybe used later
note: required by a bound in `lancer`
  --> refus/vi14_limite.rs:6:23
   |
 6 | fn lancer<F: Future + Send + 'static>(_f: F) {}
   |                       ^^^^ required by this bound in `lancer`
```

Écrire `tarifs(references, simultanees, compteurs) -> Vec<(u32, u64)>`, qui lance une tâche par référence dans un `JoinSet`, ne laisse jamais plus de `simultanees` requêtes en cours, et rend les prix triés par référence.

## Les tests à faire passer

Ils sont dans [`src/vi14_asynchrone/limite.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi14_asynchrone/limite.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::Instant;

    #[tokio::test(start_paused = true)]
    async fn jamais_plus_de_trois() {
        let c = Arc::new(Compteurs::default());
        let debut = Instant::now();
        let prix = tarifs((1..=10).collect(), 3, Arc::clone(&c)).await;
        assert_eq!(prix.len(), 10);
        assert_eq!(prix[0], (1, 1001));
        assert_eq!(c.maximum.load(Ordering::SeqCst), 3);
        // 10 requêtes, 3 par 3, de 100 ms : 4 vagues.
        assert_eq!(debut.elapsed(), Duration::from_millis(400));
    }
}
```

{{% details title="Un indice" %}}
Un `tokio::sync::Semaphore` à trois jetons : chaque tâche en prend un avant la requête et le rend en le libérant. Les compteurs sont des atomiques, qu'on ne tient jamais pendant un `.await`.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio::time::sleep;

/// Le nombre de requêtes en cours, et le maximum atteint.
#[derive(Default)]
pub struct Compteurs {
    en_cours: AtomicUsize,
    pub maximum: AtomicUsize,
}

async fn demander_prix(reference: u32, c: &Compteurs) -> (u32, u64) {
    let n = c.en_cours.fetch_add(1, Ordering::SeqCst) + 1;
    c.maximum.fetch_max(n, Ordering::SeqCst);
    sleep(Duration::from_millis(100)).await;
    c.en_cours.fetch_sub(1, Ordering::SeqCst);
    (reference, 1000 + reference as u64)
}

/// Les prix de toutes les références, sans jamais dépasser `simultanees`
/// requêtes en cours. Rendus triés par référence.
pub async fn tarifs(
    references: Vec<u32>,
    simultanees: usize,
    c: Arc<Compteurs>,
) -> Vec<(u32, u64)> {
    let jetons = Arc::new(Semaphore::new(simultanees));
    let mut taches = JoinSet::new();
    for r in references {
        let (jetons, c) = (Arc::clone(&jetons), Arc::clone(&c));
        taches.spawn(async move {
            let _jeton = jetons.acquire().await.expect("sémaphore fermé");
            demander_prix(r, &c).await
        });
    }
    let mut prix = taches.join_all().await;
    prix.sort();
    prix
}
```

Le garde d'un `std::sync::Mutex` n'est pas `Send` : un futur qui le garde pendant un `.await` ne peut pas changer de fil, et `tokio::spawn` le refuse. Même accepté, il bloquerait le fil pendant toute la requête, et les autres tâches avec lui. Le sémaphore exprime directement la règle : trois jetons, une tâche en attente tant qu'aucun n'est libre, et le jeton rendu à la libération de `_jeton`, même en cas d'erreur. Le test lit le maximum atteint, trois, et la durée : dix requêtes de 100 ms, trois par trois, font quatre vagues, 400 ms.

Sortie du script [`demo.sh`](../ensemble/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi14_asynchrone::limite::
   test vi14_asynchrone::limite::tests::jamais_plus_de_trois ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- `tokio::join!` attend plusieurs futurs ensemble : la durée est celle du plus long, pas la somme ; `.await` l'un après l'autre les met en série.
- `timeout` borne l'attente et abandonne le futur à l'échéance : un service lent ne bloque plus la commande.
- Un `Semaphore` limite les tâches simultanées ; un garde de `std::sync::Mutex` tenu pendant un `.await` rend le futur non `Send`, et bloquerait les autres tâches.
