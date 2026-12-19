---
title: "VI.17 FFI, unsafe et Miri"
bookCollapseSection: true
weight: 17
---

# Chapitre VI.17 — FFI, unsafe et Miri

*Exercices du chapitre [II.17 FFI, unsafe et Miri](../../../langage/ffi/).*

Trois exercices aux frontières de la sûreté : une fonction sûre autour d'un accès non vérifié, un appel à `strlen` de la libc, et `qsort` qui rappelle une fonction écrite en Rust.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.17.1 L'enveloppe sûre](enveloppe/) | `unsafe`, E0133, `SAFETY` |
| [VI.17.2 `strlen` de la libc](chaines/) | `extern "C"`, `CString`, `NulError` |
| [VI.17.3 `qsort` et un rappel en Rust](rappel/) | `extern "C" fn`, pointeurs bruts, `c_void` |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi17_ffi.rs), et passent `cargo test`.
