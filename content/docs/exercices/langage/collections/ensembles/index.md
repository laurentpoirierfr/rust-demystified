---
title: "VI.11.3 Ce qui manque à l'entrepôt"
weight: 3
---

# VI.11.3 Ce qui manque à l'entrepôt

*Reprend le chapitre [II.11 Les collections](../../../../langage/collections/) · `BTreeSet`, différence, intersection*

## L'énoncé

Écrire `a_reapprovisionner(commandees, en_stock) -> BTreeSet<&str>`, les références commandées absentes du stock, sans doublons, et `en_double(lyon, lille) -> Vec<&str>`, les références présentes dans les deux entrepôts, triées.

## Les tests à faire passer

Ils sont dans [`src/vi11_collections/ensembles.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi11_collections/ensembles.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn difference() {
        let manque = a_reapprovisionner(
            &["CAF-0042", "THE-0007", "CAF-0042", "EPI-0003"],
            &["THE-0007"],
        );
        assert_eq!(
            manque.into_iter().collect::<Vec<_>>(),
            ["CAF-0042", "EPI-0003"]
        );
    }

    #[test]
    fn intersection() {
        assert_eq!(
            en_double(
                &["THE-0007", "CAF-0042", "BOU-0001"],
                &["BOU-0001", "THE-0007"]
            ),
            ["BOU-0001", "THE-0007"]
        );
    }
}
```

{{% details title="Un indice" %}}
`difference` et `intersection` rendent des itérateurs de références vers les éléments : `copied()` les transforme en `&str`.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::collections::BTreeSet;

/// Ce qui est commandé et absent de l'entrepôt, trié.
pub fn a_reapprovisionner<'a>(commandees: &[&'a str], en_stock: &[&'a str]) -> BTreeSet<&'a str> {
    let commandees: BTreeSet<&str> = commandees.iter().copied().collect();
    let en_stock: BTreeSet<&str> = en_stock.iter().copied().collect();
    commandees.difference(&en_stock).copied().collect()
}

/// Les références présentes dans les deux entrepôts.
pub fn en_double<'a>(lyon: &[&'a str], lille: &[&'a str]) -> Vec<&'a str> {
    let lyon: BTreeSet<&str> = lyon.iter().copied().collect();
    let lille: BTreeSet<&str> = lille.iter().copied().collect();
    lyon.intersection(&lille).copied().collect()
}
```

Mettre les listes dans des ensembles retire les doublons (CAF-0042, commandé deux fois, n'apparaît qu'une fois) ; la différence dit ensuite la règle mot pour mot. `BTreeSet` garde les références triées, ce qui donne un bon de réapprovisionnement stable ; `HashSet` irait plus vite sur de gros volumes, au prix de l'ordre. Les ensembles empruntent les chaînes d'origine : la durée de vie `'a` de la signature dit que le résultat vit aussi longtemps que les listes.

Sortie du script [`demo.sh`](../regroupement/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi11_collections::ensembles::
   test vi11_collections::ensembles::tests::difference ... ok
   test vi11_collections::ensembles::tests::intersection ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- `entry(clé).or_insert(0)` cherche et insère en une seule recherche ; `BTreeMap` donne un ordre stable quand le rapport doit être reproductible.
- `BinaryHeap` sort toujours le plus grand ; `Reverse` le retourne, et l'ordre dérivé d'une structure départage les égalités.
- Différence et intersection d'ensembles disent la règle métier en un mot, et dédupliquent au passage.
