//! Chapitre II.11 : le catalogue, ses index et ses tris.

use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasherDefault, Hasher};

#[derive(Debug, Clone, PartialEq)]
pub struct Produit {
    pub reference: String,
    pub nom: String,
    pub categorie: String,
    pub centimes: u32,
    pub stock: u32,
}

/// Un catalogue de `n` produits, toujours le même : références `REF-000042`.
pub fn catalogue(n: usize) -> Vec<Produit> {
    let categories = ["café", "thé", "moulins", "filtres", "tasses"];
    let mut x: u64 = 7;
    (0..n)
        .map(|i| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            Produit {
                reference: format!("REF-{i:06}"),
                nom: format!("Produit {i}"),
                categorie: categories[(x % 5) as usize].to_string(),
                centimes: 100 + (x >> 8) as u32 % 9900,
                stock: (x >> 24) as u32 % 50,
            }
        })
        .collect()
}

/// Un hachage FNV-1a : plus rapide que le SipHash par défaut sur des clés
/// courtes, mais sans protection contre les clés choisies par un attaquant.
#[derive(Default)]
pub struct Fnv(u64);

impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, octets: &[u8]) {
        let mut h = if self.0 == 0 {
            0xcbf29ce484222325
        } else {
            self.0
        };
        for &o in octets {
            h ^= o as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        self.0 = h;
    }
}

pub type FnvMap<K, V> = HashMap<K, V, BuildHasherDefault<Fnv>>;

/// Les quatre index du catalogue, de la référence vers la position.
pub struct Index {
    pub vec: Vec<Produit>,
    pub trie: Vec<Produit>,
    pub hash: HashMap<String, usize>,
    pub fnv: FnvMap<String, usize>,
    pub btree: BTreeMap<String, usize>,
}

impl Index {
    pub fn new(produits: Vec<Produit>) -> Self {
        let mut trie = produits.clone();
        trie.sort_by(|a, b| a.reference.cmp(&b.reference));
        let hash = produits
            .iter()
            .enumerate()
            .map(|(i, p)| (p.reference.clone(), i))
            .collect();
        let fnv = produits
            .iter()
            .enumerate()
            .map(|(i, p)| (p.reference.clone(), i))
            .collect();
        let btree = produits
            .iter()
            .enumerate()
            .map(|(i, p)| (p.reference.clone(), i))
            .collect();
        Index {
            vec: produits,
            trie,
            hash,
            fnv,
            btree,
        }
    }

    pub fn par_parcours(&self, reference: &str) -> Option<&Produit> {
        self.vec.iter().find(|p| p.reference == reference)
    }

    pub fn par_dichotomie(&self, reference: &str) -> Option<&Produit> {
        self.trie
            .binary_search_by(|p| p.reference.as_str().cmp(reference))
            .ok()
            .map(|i| &self.trie[i])
    }

    pub fn par_hash(&self, reference: &str) -> Option<&Produit> {
        self.hash.get(reference).map(|&i| &self.vec[i])
    }

    pub fn par_fnv(&self, reference: &str) -> Option<&Produit> {
        self.fnv.get(reference).map(|&i| &self.vec[i])
    }

    pub fn par_btree(&self, reference: &str) -> Option<&Produit> {
        self.btree.get(reference).map(|&i| &self.vec[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_cinq_recherches_concordent() {
        let index = Index::new(catalogue(500));
        for r in ["REF-000000", "REF-000250", "REF-000499", "REF-999999"] {
            let attendu = index.par_parcours(r);
            assert_eq!(index.par_dichotomie(r), attendu);
            assert_eq!(index.par_hash(r), attendu);
            assert_eq!(index.par_fnv(r), attendu);
            assert_eq!(index.par_btree(r), attendu);
        }
    }
}
