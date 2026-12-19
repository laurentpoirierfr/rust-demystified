//! VI.11.1 : regrouper les ventes par catégorie, avec l'API `entry`.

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
