---
title: "VI.22.3 L'arrêt propre du préparateur"
weight: 3
---

# VI.22.3 L'arrêt propre du préparateur

*Reprend le chapitre [III.5 Tokio](../../../../bibliotheque/tokio/) · `select!`, `biased`, délai de grâce*

## L'énoncé

Écrire `preparateur(commandes, arret) -> Vec<u32>`, une tâche qui prépare les commandes une par une (300 ms chacune). Quand l'arrêt est demandé, elle finit le colis en cours, ne prend pas le suivant, et rend les commandes terminées ; elle s'arrête aussi quand la file est fermée et vide.

## Les tests à faire passer

Ils sont dans [`src/vi22_tokio/arret.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi22_tokio/arret.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::{Instant, timeout};

    #[tokio::test(start_paused = true)]
    async fn finit_le_colis_en_cours() {
        let (envoi, commandes) = mpsc::channel(16);
        let (arreter, arret) = watch::channel(false);
        for n in 1..=10 {
            envoi.send(n).await.unwrap();
        }
        let tache = tokio::spawn(preparateur(commandes, arret));

        // L'arrêt est demandé à 700 ms, pendant le troisième colis (600 à 900 ms).
        sleep(Duration::from_millis(700)).await;
        let debut = Instant::now();
        arreter.send(true).unwrap();
        // Un délai de grâce : au-delà de 2 s, on abandonnerait la tâche.
        let faites = timeout(Duration::from_secs(2), tache)
            .await
            .expect("arrêt trop lent")
            .unwrap();
        assert_eq!(faites, [1, 2, 3]);
        assert_eq!(debut.elapsed(), Duration::from_millis(200));
    }

    #[tokio::test(start_paused = true)]
    async fn s_arrete_quand_la_file_est_fermee() {
        let (envoi, commandes) = mpsc::channel(4);
        let (_arreter, arret) = watch::channel(false);
        envoi.send(7).await.unwrap();
        drop(envoi);
        assert_eq!(preparateur(commandes, arret).await, [7]);
    }
}
```

{{% details title="Un indice" %}}
Un `tokio::select!` entre `arret.changed()` et `commandes.recv()`. La préparation, elle, se fait dans le bras de `recv`, après le choix : elle n'est pas interrompue.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::time::Duration;
use tokio::sync::{mpsc, watch};
use tokio::time::sleep;

/// Le préparateur traite les commandes une par une. À l'arrêt, il finit
/// le colis en cours, puis s'arrête sans prendre le suivant. Il rend les
/// commandes terminées.
pub async fn preparateur(
    mut commandes: mpsc::Receiver<u32>,
    mut arret: watch::Receiver<bool>,
) -> Vec<u32> {
    let mut faites = Vec::new();
    loop {
        tokio::select! {
            // Vérifier l'arrêt en premier, si les deux sont prêts.
            biased;
            _ = arret.changed() => break,
            commande = commandes.recv() => {
                let Some(commande) = commande else { break };
                // Le colis lui-même n'est pas interrompu : il n'est pas dans le `select!`.
                sleep(Duration::from_millis(300)).await;
                faites.push(commande);
            }
        }
    }
    faites
}
```

`select!` attend le premier de ses futurs prêts et abandonne les autres. L'arrêt demandé à 700 ms arrive pendant le troisième colis : le préparateur n'est alors pas dans le `select!`, mais dans le `sleep` du bras, qui va jusqu'au bout. Au tour suivant, `biased` vérifie l'arrêt avant la file, qui contient encore sept commandes : sans lui, `select!` choisit au hasard entre deux branches prêtes, et le préparateur pourrait prendre un colis de plus. Le test mesure 200 ms entre la demande et la fin, le reste du troisième colis, et borne l'attente par un délai de grâce de deux secondes, au-delà duquel un vrai service abandonnerait la tâche.

Sortie du script [`demo.sh`](../acteur/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi22_tokio::arret::
   test vi22_tokio::arret::tests::finit_le_colis_en_cours ... ok
   test vi22_tokio::arret::tests::s_arrete_quand_la_file_est_fermee ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Un acteur possède son état et reçoit des messages par un `mpsc` borné ; chaque demande porte un `oneshot` pour la réponse. Pas de verrou : les demandes sont traitées une par une.
- `watch` ne garde que la dernière valeur : c'est le canal d'une configuration ou d'un état, pas d'une file de travail.
- `select!` arrête d'attendre ce qui n'est pas encore commencé ; ce qui est en cours hors du `select!` va jusqu'au bout. Un délai de grâce borne l'arrêt.
