//! VI.17.3 : `qsort` de la libc, avec une fonction de comparaison en Rust.

use std::ffi::{c_int, c_void};

unsafe extern "C" {
    /// `void qsort(void *base, size_t nmemb, size_t size,
    ///             int (*compar)(const void *, const void *))`
    fn qsort(
        base: *mut c_void,
        nmemb: usize,
        size: usize,
        compar: extern "C" fn(*const c_void, *const c_void) -> c_int,
    );
}

/// Appelée par la libc : compare deux prix, du plus cher au moins cher.
extern "C" fn plus_cher_d_abord(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY : `qsort` ne passe que des pointeurs vers des éléments du tableau
    // trié par `trier_prix`, qui sont des `u64` alignés.
    let (a, b) = unsafe { (*(a as *const u64), *(b as *const u64)) };
    b.cmp(&a) as c_int
}

/// Trie les prix en place, du plus cher au moins cher, par la libc.
pub fn trier_prix(prix: &mut [u64]) {
    // SAFETY : le pointeur, le nombre et la taille décrivent exactement la
    // tranche, empruntée de façon exclusive pendant l'appel.
    unsafe {
        qsort(
            prix.as_mut_ptr().cast(),
            prix.len(),
            size_of::<u64>(),
            plus_cher_d_abord,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::trier_prix;

    #[test]
    fn comme_sort_by() {
        let mut prix = [3490, 890, 4590, 1890, 890];
        trier_prix(&mut prix);
        assert_eq!(prix, [4590, 3490, 1890, 890, 890]);
        let mut vide: [u64; 0] = [];
        trier_prix(&mut vide);
    }
}
