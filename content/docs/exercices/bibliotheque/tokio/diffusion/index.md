---
title: "VI.22.2 La remise du jour"
weight: 2
---

# VI.22.2 La remise du jour

*Reprend le chapitre [III.5 Tokio](../../../../bibliotheque/tokio/) · `watch`, `changed`, `borrow_and_update`*

## L'énoncé

Le service marketing publie la remise du jour ; toutes les caisses doivent appliquer la dernière remise publiée. Écrire `Caisse::new(remise: watch::Receiver<u32>)`, `prix(&self, centimes) -> u64` avec la remise en vigueur, et `prochaine_remise(&mut self) -> Option<u32>`, qui attend la prochaine publication.

## Les tests à faire passer

Ils sont dans [`src/vi22_tokio/diffusion.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi22_tokio/diffusion.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn la_derniere_valeur_seulement() {
        let (publier, recevoir) = watch::channel(0);
        let mut caisse = Caisse::new(recevoir.clone());
        let autre = Caisse::new(recevoir);
        assert_eq!(caisse.prix(3490), 3490);

        // Trois publications avant que la caisse ne regarde : `watch` ne
        // garde que la dernière, contrairement à un canal `mpsc`.
        for remise in [10, 15, 20] {
            publier.send(remise).unwrap();
        }
        assert_eq!(caisse.prochaine_remise().await, Some(20));
        assert_eq!((caisse.prix(3490), autre.prix(3490)), (2792, 2792));

        drop(publier);
        assert_eq!(caisse.prochaine_remise().await, None);
    }
}
```

{{% details title="Un indice" %}}
`borrow()` lit la valeur actuelle sans attendre. `changed().await` attend une valeur non encore vue, et échoue quand l'émetteur a disparu.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use tokio::sync::watch;

/// Une caisse : elle lit toujours la dernière remise publiée.
pub struct Caisse {
    remise: watch::Receiver<u32>,
}

impl Caisse {
    pub fn new(remise: watch::Receiver<u32>) -> Self {
        Caisse { remise }
    }

    /// Le prix remisé avec la remise en vigueur, sans attendre.
    pub fn prix(&self, centimes: u64) -> u64 {
        let pourcent = *self.remise.borrow() as u64;
        centimes - centimes * pourcent / 100
    }

    /// Attend la prochaine remise publiée et la rend ; `None` si le
    /// publicateur a disparu.
    pub async fn prochaine_remise(&mut self) -> Option<u32> {
        self.remise.changed().await.ok()?;
        Some(*self.remise.borrow_and_update())
    }
}
```

Les trois publications successives n'arrivent pas comme trois messages : `watch` remplace la valeur, et la caisse ne voit que 20 %. C'est exactement ce que veut une configuration ; pour des commandes, où chaque message compte, ce serait une perte, et il faut un `mpsc`. `borrow()` rend un garde qui bloque les publications tant qu'il vit : on copie la valeur et on le relâche aussitôt. `borrow_and_update` marque la valeur comme vue, pour que le prochain `changed` attende vraiment une nouvelle publication.

Sortie du script [`demo.sh`](../acteur/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi22_tokio::diffusion::
   test vi22_tokio::diffusion::tests::la_derniere_valeur_seulement ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
