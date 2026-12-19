---
title: "VI.17.3 `qsort` et un rappel en Rust"
weight: 3
---

# VI.17.3 `qsort` et un rappel en Rust

*Reprend le chapitre [II.17 FFI, unsafe et Miri](../../../../langage/ffi/) · `extern "C" fn`, pointeurs bruts, `c_void`*

## L'énoncé

Écrire `trier_prix(prix: &mut [u64])`, qui trie les prix du plus cher au moins cher avec la fonction C `qsort`, en lui passant une fonction de comparaison écrite en Rust.

## Les tests à faire passer

Ils sont dans [`src/vi17_ffi/rappel.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi17_ffi/rappel.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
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
```

{{% details title="Un indice" %}}
`qsort` reçoit un `*mut c_void`, le nombre d'éléments, leur taille, et une fonction `extern "C" fn(*const c_void, *const c_void) -> c_int`. Dans la comparaison, convertir chaque pointeur en `*const u64` avant de le lire.
{{% /details %}}

{{% details title="La solution" %}}
```rust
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
```

La libc ne connaît pas les types de Rust : elle voit une zone de mémoire, un nombre d'éléments et leur taille. Le `SAFETY` de `trier_prix` dit pourquoi cette description est exacte ; celui du rappel, pourquoi les pointeurs reçus sont des `u64` lisibles. `b.cmp(&a) as c_int` donne -1, 0 ou 1, comme l'attend `qsort`, et l'ordre inversé trie du plus cher au moins cher. Le rappel ne doit pas paniquer : une panique qui traverserait le code C interromprait le programme. Ici, la comparaison ne peut pas paniquer. Dans du vrai code, `sort_unstable_by` fait mieux sans `unsafe` : cet exercice montre la mécanique des rappels, utile pour les bibliothèques C qui en demandent.

Sortie du script [`demo.sh`](../enveloppe/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi17_ffi::rappel::
   test vi17_ffi::rappel::tests::comme_sort_by ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- `unsafe` ne débranche rien : il permet cinq opérations de plus (E0133), dont le programmeur garantit les conditions, écrites dans un commentaire `SAFETY`.
- Une fonction sûre vérifie ce qu'exige le code `unsafe` qu'elle enveloppe : l'appelant ne peut pas provoquer de comportement indéfini, quelles que soient ses entrées.
- Vers le C, `CString` ajoute l'octet nul final et refuse un nul intérieur ; un rappel `extern "C" fn` reçoit des pointeurs bruts, à convertir sous les garanties de l'appelant C.
