---
title: "VI.17.2 `strlen` de la libc"
weight: 2
---

# VI.17.2 `strlen` de la libc

*Reprend le chapitre [II.17 FFI, unsafe et Miri](../../../../langage/ffi/) · `extern "C"`, `CString`, `NulError`*

## L'énoncé

Écrire `longueur_c(libelle: &str) -> Result<usize, NulError>`, qui mesure le libellé avec la fonction C `strlen`, déclarée dans un bloc `unsafe extern "C"`.

## Les tests à faire passer

Ils sont dans [`src/vi17_ffi/chaines.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi17_ffi/chaines.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::longueur_c;

    #[test]
    fn des_octets_pas_des_caracteres() {
        assert_eq!(longueur_c("Moulin"), Ok(6));
        // « é » fait deux octets en UTF-8.
        assert_eq!(longueur_c("Théière"), Ok(9));
    }

    #[test]
    fn octet_nul_refuse() {
        let e = longueur_c("Moulin\0caché").unwrap_err();
        assert_eq!(e.nul_position(), 6);
    }
}
```

{{% details title="Un indice" %}}
Une chaîne C se termine par un octet nul, une `&str` non. `CString::new` ajoute ce nul, et échoue si le texte en contient déjà un.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::ffi::{CString, NulError, c_char};

unsafe extern "C" {
    /// `size_t strlen(const char *s)`, de la libc.
    fn strlen(s: *const c_char) -> usize;
}

/// La longueur en octets du libellé, mesurée par la libc. Un libellé qui
/// contient un octet nul ne peut pas devenir une chaîne C.
pub fn longueur_c(libelle: &str) -> Result<usize, NulError> {
    let c = CString::new(libelle)?;
    // SAFETY : `c` est terminée par un octet nul et vit jusqu'à la fin de
    // l'appel ; `strlen` ne fait que lire.
    Ok(unsafe { strlen(c.as_ptr()) })
}
```

La déclaration `unsafe extern "C"` décrit la fonction C ; le compilateur ne peut pas vérifier qu'elle est juste, d'où `unsafe` à la déclaration, et à l'appel. `CString` garantit la seule condition de `strlen` : un nul final, et aucun avant. Un libellé « Moulin\0caché » est refusé, au lieu d'être mesuré à 6 octets en silence. `strlen` compte des octets : « Théière » en fait 9, pour 7 caractères. La `CString` doit vivre pendant tout l'appel : écrire `CString::new(…)?.as_ptr()` sur une ligne, puis appeler, donnerait un pointeur vers une chaîne déjà libérée.

Sortie du script [`demo.sh`](../enveloppe/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi17_ffi::chaines::
   test vi17_ffi::chaines::tests::des_octets_pas_des_caracteres ... ok
   test vi17_ffi::chaines::tests::octet_nul_refuse ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
