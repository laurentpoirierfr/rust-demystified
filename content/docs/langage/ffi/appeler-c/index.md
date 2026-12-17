---
title: "II.17.1 Appeler la bibliothèque C"
weight: 1
---

# II.17.1 Appeler la bibliothèque C

## Compiler le C avec Cargo

La bibliothèque est un fichier C et son en-tête
([`c/taxes.h`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/ffi/c/taxes.h)) :

```c
/* Le taux de TVA d'un pays, en pour mille ; -1 si le pays est inconnu. */
int32_t taxes_taux(const char *pays);

/* Remplit *facture ; rend 0, ou -1 si le pays est inconnu. */
int taxes_facturer(const char *pays, uint32_t ht, Facture *facture);

/* Additionne la TVA de n montants. */
uint64_t taxes_total_tva(const uint32_t *montants, size_t n, int32_t taux);

/* Rend une mention légale allouée par malloc : à rendre par taxes_liberer. */
char *taxes_mention(const char *pays);
void taxes_liberer(char *mention);
```

Un **script de construction**, `build.rs`, est un programme Rust que Cargo
compile et exécute avant le paquet. Avec la crate `cc`, il compile le C et
indique à Cargo de lier le résultat
([`build.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/ffi/build.rs)) :

```rust
fn main() {
    println!("cargo::rerun-if-changed=c/taxes.c");
    println!("cargo::rerun-if-changed=c/taxes.h");
    cc::Build::new().file("c/taxes.c").warnings(true).compile("taxes");
}
```

## Déclarer les fonctions C

Rust ne lit pas les en-têtes C. Les fonctions se déclarent dans un bloc
`extern "C"`, avec des types de même représentation : `*const c_char` pour
`const char *`, `u32` pour `uint32_t`, et une structure marquée
`#[repr(C)]`, pour que ses champs soient rangés dans l'ordre et avec
l'alignement du C ([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/ffi/src/lib.rs)) :

```rust
unsafe extern "C" {
    fn taxes_taux(pays: *const c_char) -> i32;
    fn taxes_facturer(pays: *const c_char, ht: u32, facture: *mut Facture) -> c_int;
    fn taxes_total_tva(montants: *const u32, n: usize, taux: i32) -> u64;
    fn taxes_mention(pays: *const c_char) -> *mut c_char;
    fn taxes_liberer(mention: *mut c_char);
}
```

Le compilateur ne peut pas vérifier que ces déclarations correspondent au
C : un `u32` à la place d'un `u64` compilerait et lirait n'importe quoi.
Depuis l'édition 2024, le bloc doit donc être marqué `unsafe`. Sortie du
script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- rustc --edition 2024 refus/extern_2024.rs
error: extern blocks must be unsafe
 --> refus/extern_2024.rs:4:1
  |
4 |   extern "C" {
  |   ^
  |   |
  |  _help: needs `unsafe` before the extern keyword: `unsafe`
```

Et chaque appel d'une fonction C demande un bloc `unsafe` :

```text
-- rustc --edition 2024 refus/sans_unsafe.rs
error[E0133]: call to unsafe function `strlen` is unsafe and requires unsafe block
 --> refus/sans_unsafe.rs:9:13
  |
9 |     let n = strlen(c"Moulin".as_ptr());
  |             ^^^^^^^^^^^^^^^^^^^^^^^^^^ call to unsafe function
```

> [!TIP]
> Pour une vraie bibliothèque, on n'écrit pas les déclarations à la main :
> l'outil `bindgen` les génère à partir des en-têtes C.

## Une API sûre autour d'appels non sûrs

Le reste du programme ne doit pas voir de pointeurs. Chaque fonction C est
enveloppée dans une fonction Rust sûre, qui convertit les types, vérifie ce
que le C ne vérifie pas, et dit dans un commentaire `SAFETY` pourquoi
l'appel est correct :

```rust
pub fn taux(pays: &str) -> Result<u32, ErreurTaxes> {
    let pays_c = pays_c(pays)?;
    // SAFETY : pays_c est une chaîne C valide, terminée par un nul, qui vit
    // jusqu'à la fin de l'appel ; taxes_taux ne la garde pas.
    let taux = unsafe { taxes_taux(pays_c.as_ptr()) };
    u32::try_from(taux).map_err(|_| ErreurTaxes::PaysInconnu(pays.to_string()))
}
```

- Une chaîne Rust n'est pas une chaîne C : elle connaît sa longueur, et
  n'a pas d'octet nul final. `CString::new` en fait une copie terminée par
  un nul, et refuse un nul au milieu, qui couperait la chaîne côté C.
- Le code de retour `-1` devient une erreur typée.

La mémoire allouée par le C doit être rendue au C, une seule fois :

```rust
pub fn mention(pays: &str) -> Result<String, ErreurTaxes> {
    taux(pays)?; // le C ne vérifie pas le pays : on le fait avant
    let pays_c = pays_c(pays)?;
    // SAFETY : pays_c est valide pendant l'appel.
    let brut = unsafe { taxes_mention(pays_c.as_ptr()) };
    if brut.is_null() {
        return Err(ErreurTaxes::PaysInconnu(pays.to_string()));
    }
    // SAFETY : brut est une chaîne C terminée par un nul, allouée par le C ;
    // on la copie avant de la rendre, une seule fois, à taxes_liberer.
    let texte = unsafe { CStr::from_ptr(brut) }
        .to_string_lossy()
        .into_owned();
    unsafe { taxes_liberer(brut) };
    Ok(texte)
}
```

L'appelant reçoit une `String` Rust ordinaire, et n'a rien à libérer.

```text
== 1. appeler la bibliothèque C
-- cargo run --release --bin factures
-- "FR" : taux Ok(200)
-- "DE" : taux Ok(190)
-- "CH" : taux Ok(81)
-- "XX" : taux Err(PaysInconnu("XX"))
-- "F\0R" : taux Err(PaysInvalide)
-- facturer("FR", 3490) = Ok(Facture { ht: 3490, tva: 698, ttc: 4188 })
-- mention("BE") = Ok("TVA BE 21,0 %")
-- 10000 mentions, 130000 octets copiés
```

## Le coût d'un appel

```text
-- TVA de 10 000 000 de montants
   un appel C pour tout               total 9999016883 ·   8.2 ms
   en Rust                            total 9999016883 ·   7.1 ms
   un appel C par montant             total 9999016883 ·  22.7 ms
```

Un appel C coûte celui d'un appel de fonction ordinaire : pas de
conversion, pas de changement de pile, contrairement à cgo en Go, qui
change de pile à chaque appel. Mais le compilateur Rust ne voit pas le
corps de la fonction C, et ne peut pas l'intégrer dans la boucle : un appel
par montant coûte environ 1,5 ns de plus par montant. La règle : passer au
C des lots de données, pas des éléments un par un.
