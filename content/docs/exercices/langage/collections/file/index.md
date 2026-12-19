---
title: "VI.11.2 Les commandes les plus urgentes"
weight: 2
---

# VI.11.2 Les commandes les plus urgentes

*Reprend le chapitre [II.11 Les collections](../../../../langage/collections/) · `BinaryHeap`, `Reverse`, ordre dérivé*

## L'énoncé

Les commandes à préparer arrivent dans le désordre. Écrire `ordre_de_preparation(commandes: Vec<APreparer>) -> Vec<u32>`, qui rend les numéros de la limite d'expédition la plus proche à la plus lointaine, et, à limite égale, du plus petit numéro au plus grand.

## Les tests à faire passer

Ils sont dans [`src/vi11_collections/file.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi11_collections/file.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_plus_urgentes_d_abord() {
        let commandes = vec![
            APreparer {
                limite: 17 * 60,
                numero: 1,
            },
            APreparer {
                limite: 12 * 60,
                numero: 2,
            },
            APreparer {
                limite: 17 * 60,
                numero: 0,
            },
            APreparer {
                limite: 9 * 60,
                numero: 3,
            },
        ];
        assert_eq!(ordre_de_preparation(commandes), [3, 2, 0, 1]);
    }
}
```

{{% details title="Un indice" %}}
Dériver `Ord` pour `APreparer` avec la limite comme premier champ et le numéro comme second. `BinaryHeap` rend le plus grand : envelopper dans `std::cmp::Reverse`.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Une commande à préparer : l'heure limite d'expédition, en minutes, et son numéro.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct APreparer {
    pub limite: u32,
    pub numero: u32,
}

/// Les numéros des commandes, de l'heure limite la plus proche à la plus
/// lointaine ; à heure égale, le plus petit numéro d'abord.
pub fn ordre_de_preparation(commandes: Vec<APreparer>) -> Vec<u32> {
    // `BinaryHeap` sort le plus grand : `Reverse` en fait le plus petit.
    let mut tas: BinaryHeap<Reverse<APreparer>> = commandes.into_iter().map(Reverse).collect();
    let mut ordre = Vec::with_capacity(tas.len());
    while let Some(Reverse(c)) = tas.pop() {
        ordre.push(c.numero);
    }
    ordre
}
```

Le tas binaire garde le plus grand élément accessible en temps constant, et chaque ajout ou retrait coûte un logarithme : c'est la structure d'une file de priorité, où de nouvelles commandes arrivent pendant la préparation. Ici, un simple tri aurait suffi, mais le tas reste le bon choix dès que la file se remplit au fil de l'eau. `Reverse` inverse l'ordre sans écrire d'implémentation, et l'ordre dérivé, champ par champ, départage deux commandes de 17 h par leur numéro.

Sortie du script [`demo.sh`](../regroupement/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi11_collections::file::
   test vi11_collections::file::tests::les_plus_urgentes_d_abord ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
