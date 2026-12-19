---
title: "VI.24.2 Le contexte de la commande"
weight: 2
---

# VI.24.2 Le contexte de la commande

*Reprend le chapitre [III.7 Les traces](../../../../bibliotheque/traces/) · `#[instrument]`, `skip`, `fields`*

## L'énoncé

Écrire `traiter(numero_commande, references)`, qui réserve le stock de chaque référence puis annonce la commande prête. Chaque événement émis pendant le traitement, y compris dans les fonctions appelées, doit porter le numéro de commande et le nombre de lignes, sans qu'on les répète.

## Les tests à faire passer

Ils sont dans [`src/vi24_traces/spans.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi24_traces/spans.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::traiter;
    use crate::vi24_traces::capture::en_texte;

    #[test]
    fn le_contexte_suit() {
        let texte = en_texte(|| traiter(1042, &["CAF-0042", "THE-0007"]));
        let lignes: Vec<&str> = texte.lines().collect();
        assert_eq!(lignes.len(), 3);
        assert!(
            lignes
                .iter()
                .all(|l| l.contains("traiter{numero_commande=1042 lignes=2}"))
        );
        assert!(lignes[1].ends_with("stock réservé reference=\"THE-0007\""));
    }
}
```

{{% details title="Un indice" %}}
`#[instrument(skip(references), fields(lignes = references.len()))]` ouvre un span à chaque appel, avec les arguments non ignorés et les champs ajoutés.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use tracing::{info, instrument};

fn reserver_stock(reference: &str) {
    info!(reference, "stock réservé");
}

/// Tous les événements émis pendant le traitement portent le numéro de commande,
/// sans le répéter dans chaque appel.
#[instrument(skip(references), fields(lignes = references.len()))]
pub fn traiter(numero_commande: u32, references: &[&str]) {
    for r in references {
        reserver_stock(r);
    }
    info!("commande prête");
}
```

Le span `traiter{numero_commande=1042 lignes=2}` est ouvert pendant tout l'appel : les trois événements l'affichent, même celui de `reserver_stock`, qui ne connaît pas la commande. Le contexte suit l'exécution, pas les paramètres. `skip(references)` évite de journaliser la liste entière, qui pourrait être longue ; `fields` la résume par sa longueur. Dans du code asynchrone, le span suit la tâche d'un `.await` à l'autre, ce qui distingue deux commandes traitées en même temps (chapitre III.7).

Sortie du script [`demo.sh`](../evenements/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi24_traces::spans::
   test vi24_traces::spans::tests::le_contexte_suit ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
