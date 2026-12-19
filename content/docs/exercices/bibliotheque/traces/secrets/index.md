---
title: "VI.24.3 Le numéro de carte"
weight: 3
---

# VI.24.3 Le numéro de carte

*Reprend le chapitre [III.7 Les traces](../../../../bibliotheque/traces/) · `Debug` masqué, `#[instrument]` sans `skip`*

## L'énoncé

Le paiement contient le numéro de carte. Écrire `Secret<T>` dont `Debug` affiche `Secret(***)`, l'utiliser dans `Paiement`, et vérifier qu'un `#[instrument]` sans `skip` sur `payer(&Paiement)` n'écrit pas le numéro, tandis que l'événement donne les quatre derniers chiffres.

## Les tests à faire passer

Ils sont dans [`src/vi24_traces/secrets.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi24_traces/secrets.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::vi24_traces::capture::en_texte;

    #[test]
    fn la_carte_n_apparait_pas() {
        let p = Paiement {
            numero_commande: 1042,
            carte: Secret::new("4970101234567890".into()),
        };
        let texte = en_texte(|| {
            payer(&p);
        });
        assert!(texte.contains("carte: Secret(***)"));
        assert!(texte.contains("fin_de_carte=\"7890\""));
        assert!(!texte.contains("4970101234567890"));
    }
}
```

{{% details title="Un indice" %}}
`#[instrument]` journalise chaque argument avec `{:?}`. `#[derive(Debug)]` sur `Paiement` appelle le `Debug` de chaque champ, donc celui de `Secret`.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::fmt;

use tracing::{info, instrument};

/// Une valeur sensible : `Debug` ne l'affiche pas, et elle n'implémente pas `Display`.
pub struct Secret<T>(T);

impl<T> Secret<T> {
    pub fn new(valeur: T) -> Self {
        Secret(valeur)
    }

    pub fn exposer(&self) -> &T {
        &self.0
    }
}

impl<T> fmt::Debug for Secret<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(***)")
    }
}

#[derive(Debug)]
pub struct Paiement {
    pub numero_commande: u32,
    pub carte: Secret<String>,
}

/// `#[instrument]` journalise tous les arguments avec `Debug` : sans `Secret`,
/// le numéro de carte y serait.
#[instrument]
pub fn payer(paiement: &Paiement) -> bool {
    let carte = paiement.carte.exposer();
    let fin = &carte[carte.len().saturating_sub(4)..];
    info!(fin_de_carte = fin, "autorisation demandée");
    true
}
```

`#[instrument]` sans `skip` est pratique et dangereux : il écrit tous les arguments, et un `Paiement` avec un numéro de carte en `String` y serait en clair. Le type `Secret` rend la fuite impossible par construction : son `Debug` masque la valeur, et il n'implémente pas `Display`, si bien que `info!(%carte)` serait refusé à la compilation. Lire la valeur demande d'appeler `exposer()`, un geste visible en revue. Le test cherche le numéro complet dans toute la sortie : c'est le test à écrire pour chaque donnée sensible, puisque personne ne relit les journaux avant qu'il ne soit trop tard.

Sortie du script [`demo.sh`](../evenements/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi24_traces::secrets::
   test vi24_traces::secrets::tests::la_carte_n_apparait_pas ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Un événement porte des champs typés plutôt qu'une phrase à analyser : le même appel donne une ligne lisible en texte et un objet interrogeable en JSON.
- Un span porte le contexte (la commande, le nombre de lignes) : chaque événement émis dedans en hérite, sans répéter les champs.
- `#[instrument]` journalise tous les arguments par `Debug` : `skip` ou un type `Secret` dont `Debug` masque la valeur évitent les fuites, et un test le vérifie.
