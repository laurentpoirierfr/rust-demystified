---
title: "IV.5.1 Quinze versions mesurées"
weight: 1
---

# IV.5.1 Quinze versions mesurées

## Les stabilisations, comptées dans les sources

Le composant `rust-src` installe les sources de la bibliothèque standard du
compilateur. Chaque élément stable y porte sa version de stabilisation ; un
script les compte, version par version
([`scripts/stabilisations.sh`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/scripts/stabilisations.sh)).
Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. quinze versions mesurées
-- rustc 1.100.1 (20ddd0171 2026-11-25) : attributs #[stable(since = …)] dans library/
   version  fonctionnalités  éléments  les plus fournies
   1.86                  10        30  float_next_up_down get_many_mut const_str_split_at
   1.87                  21       132  anonymous_pipe const_vec_string_slice extract_if
   1.88                  12        44  slice_as_chunks hash_extract_if const_cell
   1.89                  16        80  keylocker_x86 sha512_sm_x86 file_lock
   1.90                   4        30  const_float_round_methods c_string_eq_c_str mixed_integer_ops_unsigned_sub
   1.91                  22       121  strict_overflow_ops btree_extract_if eq_str_for_path
   1.92                   8        17  new_zeroed_alloc btree_entry_insert const_slice_rotate
   1.93                  12        55  s390x_target_feature_vector core_slice_as_array unchecked_shifts
   1.94                  10      1251  stdarch_x86_avx512fp16 stdarch_neon_fp16 riscv_ratified_v2
   1.95                  12        70  new_range_inclusive_api more_conversion_trait_impls alloc_layout_extra
   1.96                   6        59  new_range_api new_range_from_api new_range_to_inclusive_api
   1.97                  10        35  int_lowest_highest_one isolate_most_least_significant_one uint_bit_width
   1.98                  17        88  float_algebraic stdarch_neon_dotprod int_format_into
   1.99                   9        42  boxed_array_value_iter c_variadic layout_for_ptr
   1.100                14        80  allocator_api never_type drop_guard
```

Une **fonctionnalité** est un nom de porte (`extract_if`) ; elle couvre un
ou plusieurs **éléments** (une méthode sur `Vec`, la même sur `LinkedList`).
Ce qu'on lit dans ce tableau :

- **Un débit régulier** : de 4 à 22 fonctionnalités par version, 183 en
  tout. Aucune version ne concentre les nouveautés.
- **1.94 est une exception de volume, pas d'importance** : 1 206 de ses
  1 251 éléments sont des intrinsèques SIMD (AVX-512 FP16 sur x86, FP16 de
  NEON sur ARM), des fonctions qui correspondent chacune à une instruction
  du processeur.
- **Les noms racontent l'époque** : `anonymous_pipe` (1.87, des tubes
  anonymes), `file_lock` (1.89, le verrouillage de fichiers), les
  opérations `strict_*` (1.91, qui paniquent au débordement même en
  release), une nouvelle API des intervalles (1.95 et 1.96, des types
  `Range` qui sont `Copy`), et, en 1.100, l'API des allocateurs, le type
  `!` et `DropGuard`.
- **Beaucoup de `const_*`** : des fonctions existantes qui deviennent
  utilisables dans les constantes, version après version.

## Le langage, selon nightly

Les fonctionnalités du langage ne sont pas dans la bibliothèque. Mais
nightly accepte `#![feature(x)]` pour une fonctionnalité déjà stable, en
avertissant depuis quand elle l'est. Une liste de 107 noms de portes,
connues ou supposées
([`temoins/sondes.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/sondes.rs)),
donne une chronologie
([`scripts/sondes.sh`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/scripts/sondes.sh)) :

```text
-- rustc 1.102.0-nightly (09a4ad6b6 2026-12-16) : #![feature(…)] sur des fonctionnalités du langage
   1.86  target_feature_11
   1.86  trait_upcasting
   1.87  asm_goto
   1.87  precise_capturing_in_traits
   1.88  cfg_boolean_literals
   1.88  let_chains
   1.88  naked_functions
   1.89  avx512_target_feature
   1.89  generic_arg_infer
   1.89  repr128
   1.91  sse4a_target_feature
   1.91  tbm_target_feature
   1.95  if_let_guard
   1.99  c_variadic
   1.100  never_type
```

La sonde ne trouve que ce qu'on lui demande : une fonctionnalité dont le
nom n'est pas dans la liste n'apparaît pas. Les autres noms de la liste
sont soit encore instables (les blocs `try`, la spécialisation, les
générateurs `gen`), soit inconnus de ce nightly. La liste complète est dans
les notes de version de chaque Rust ; ce tableau n'en est qu'un échantillon,
mais vérifié.

Ce qu'on y voit : des fonctionnalités de bas niveau (`asm_goto`,
`naked_functions`, des familles d'instructions x86), deux nouveautés de
syntaxe attendues depuis 2018 (`let_chains`, `if_let_guard`), et, en 1.100,
le type `!`, en attente depuis dix ans. Les pages suivantes en essaient
trois, avec la version d'avant et celle d'après.
