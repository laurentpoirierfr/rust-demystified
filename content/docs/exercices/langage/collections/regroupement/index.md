---
title: "VI.11.1 Les ventes par catégorie"
weight: 1
---

# VI.11.1 Les ventes par catégorie

*Reprend le chapitre [II.11 Les collections](../../../../langage/collections/) · `HashMap`, `entry`, `BTreeMap`*

## L'énoncé

Écrire `par_categorie(ventes: &[(&str, u64)]) -> HashMap<String, u64>`, le total des ventes par catégorie, en une seule recherche par vente, puis `rapport(ventes) -> Vec<String>`, les mêmes totaux triés par catégorie.

## Les tests à faire passer

Ils sont dans [`src/vi11_collections/regroupement.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi11_collections/regroupement.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const VENTES: [(&str, u64); 5] = [
        ("thé", 890),
        ("café", 3490),
        ("thé", 1290),
        ("épices", 590),
        ("café", 1890),
    ];

    #[test]
    fn totaux() {
        let t = par_categorie(&VENTES);
        assert_eq!(t["thé"], 2180);
        assert_eq!(t.get("vaisselle"), None);
    }

    #[test]
    fn rapport_dans_l_ordre() {
        // L'ordre de `BTreeMap` est celui des octets : « épices » (é, 0xC3) vient après « thé ».
        assert_eq!(
            rapport(&VENTES),
            ["café : 5380", "thé : 2180", "épices : 590"]
        );
    }
}
```

{{% details title="Un indice" %}}
`entry` rend une place dans la table, occupée ou libre ; `or_insert(0)` la remplit si besoin et rend un `&mut u64`. Pour l'ordre, collecter dans une `BTreeMap`.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::collections::{BTreeMap, HashMap};

/// Le total des ventes par catégorie.
pub fn par_categorie(ventes: &[(&str, u64)]) -> HashMap<String, u64> {
    let mut totaux = HashMap::new();
    for &(categorie, montant) in ventes {
        *totaux.entry(categorie.to_string()).or_insert(0) += montant;
    }
    totaux
}

/// Les mêmes totaux, triés par catégorie pour un rapport stable.
pub fn rapport(ventes: &[(&str, u64)]) -> Vec<String> {
    let trie: BTreeMap<_, _> = par_categorie(ventes).into_iter().collect();
    trie.into_iter()
        .map(|(c, total)| format!("{c} : {total}"))
        .collect()
}
```

Avec `contains_key` puis `insert`, ou `get_mut` puis `insert`, la table serait parcourue deux fois et le code aurait deux branches. `entry` fait une seule recherche et rend une référence vers la valeur, créée à zéro si elle manquait : `*… += montant` suffit. L'ordre d'itération d'une `HashMap` change d'une exécution à l'autre (ses clés de hachage sont aléatoires, contre les attaques par collisions) : un rapport reproductible passe par une `BTreeMap`. Son ordre est celui des octets UTF-8, d'où « épices » après « thé » : pour un ordre alphabétique français, il faudrait une collation, celle de la bibliothèque icu_collator par exemple.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi11_collections::regroupement::
   test vi11_collections::regroupement::tests::rapport_dans_l_ordre ... ok
   test vi11_collections::regroupement::tests::totaux ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
