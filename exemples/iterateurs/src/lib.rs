//! Chapitre II.10 : le chiffre d'affaires, en boucle ou en itérateurs.

/// Une ligne de vente : catégorie (0 à 7), quantité, prix en centimes.
#[derive(Debug, Clone, Copy)]
pub struct Vente {
    pub categorie: u8,
    pub quantite: u32,
    pub centimes: u32,
    pub remboursee: bool,
}

/// Des ventes toujours les mêmes, tirées par xorshift.
pub fn ventes(n: usize) -> Vec<Vente> {
    let mut x: u64 = 42;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            Vente {
                categorie: (x % 8) as u8,
                quantite: 1 + (x >> 8) as u32 % 5,
                centimes: 100 + (x >> 16) as u32 % 5000,
                remboursee: (x >> 40).is_multiple_of(20),
            }
        })
        .collect()
}

/// Le chiffre d'affaires des ventes non remboursées d'une catégorie : en
/// boucle, comme en C.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn ca_boucle(ventes: &[Vente], categorie: u8) -> u64 {
    let mut total: u64 = 0;
    let mut i = 0;
    while i < ventes.len() {
        let v = &ventes[i];
        if v.categorie == categorie && !v.remboursee {
            total += v.quantite as u64 * v.centimes as u64;
        }
        i += 1;
    }
    total
}

/// Le même calcul, en chaîne d'itérateurs.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn ca_iterateurs(ventes: &[Vente], categorie: u8) -> u64 {
    ventes
        .iter()
        .filter(|v| v.categorie == categorie && !v.remboursee)
        .map(|v| v.quantite as u64 * v.centimes as u64)
        .sum()
}

/// Le chiffre d'affaires de chaque catégorie, en un passage.
pub fn ca_par_categorie(ventes: &[Vente]) -> [u64; 8] {
    ventes
        .iter()
        .filter(|v| !v.remboursee)
        .fold([0; 8], |mut totaux, v| {
            totaux[v.categorie as usize] += v.quantite as u64 * v.centimes as u64;
            totaux
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boucle_et_iterateurs_concordent() {
        let v = ventes(10_000);
        let par_categorie = ca_par_categorie(&v);
        for c in 0..8 {
            assert_eq!(ca_boucle(&v, c), ca_iterateurs(&v, c));
            assert_eq!(ca_boucle(&v, c), par_categorie[c as usize]);
        }
    }
}
