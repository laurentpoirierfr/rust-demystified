---
title: "IV.5.3 La bibliothèque"
weight: 3
---

# IV.5.3 La bibliothèque

## Le cycle de vie d'une API

Un programme qui utilise des API stabilisées entre 1.86 et 1.100
([`temoins/nouveautes.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/nouveautes.rs)),
compilé par huit compilateurs. Pour chacun, un script classe ce qui manque :
les noms **absents** (le compilateur ne les connaît pas) et les
fonctionnalités **instables** (il les connaît, derrière une porte)
([`scripts/erreurs.sh`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/scripts/erreurs.sh)).
Sortie du script [`demo.sh`](../mesure/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. la bibliothèque
-- rustc +<version> --edition 2024 temoins/nouveautes.rs : ce qui manque
   1.85.0   absents : assert_matches from_fn get_disjoint_mut push_mut std::mem::DropGuard toggle trim_prefix instables : extract_if
   1.86.0   absents : assert_matches from_fn push_mut std::mem::DropGuard toggle trim_prefix instables : extract_if
   1.87.0   absents : assert_matches from_fn push_mut std::mem::DropGuard toggle trim_prefix instables : -
   1.88.0   absents : assert_matches from_fn push_mut std::mem::DropGuard toggle trim_prefix instables : -
   1.94.0   absents : assert_matches toggle                              instables : drop_guard push_mut trim_prefix_suffix vec_from_fn
   1.95.0   absents : toggle                                             instables : assert_matches drop_guard trim_prefix_suffix vec_from_fn
   1.99.0   absents : -                                                  instables : bool_toggle drop_guard trim_prefix_suffix vec_from_fn
   1.100.1  absents : -                                                  instables : -
```

Chaque API suit le même chemin : **absente**, puis **instable** (ajoutée sur
nightly, utilisable derrière `#![feature]`), puis **stable**. `push_mut` est
absente en 1.88, instable en 1.94, stable en 1.95. `DropGuard` est absent en
1.88, instable de 1.94 à 1.99, stable en 1.100. `get_disjoint_mut` est
stable dès 1.86 : il était instable sous un autre nom (`get_many_mut`), et le
nom a changé avant la stabilisation, ce que la porte permet.

Le programme, compilé par Rust 1.100.1 :

```text
-- rustc +stable --edition 2024 temoins/nouveautes.rs
-- ./prog
1.86 get_disjoint_mut : 2 480
1.87 extract_if : [3490, 200, 4900] restent, 2 retirées
1.95 push_mut : [("Moulin", 2)]
1.96 assert_matches! : vérifié
1.100 Vec::from_fn : [0, 10, 20, 30, 40, 50, 60] ; toggle : true ; trim_prefix : CAF-0042
1.100 traitement du panier
1.100 DropGuard : panier-17 libéré
```

- `get_disjoint_mut` rend plusieurs références mutables dans une même table,
  en vérifiant que les clés sont distinctes : ce que le vérificateur
  d'emprunts interdisait de faire avec deux `get_mut` (chapitre II.4).
- `extract_if` retire en parcourant, sans indices ni seconde passe.
- `push_mut` ajoute un élément et rend une référence vers lui.
- `DropGuard` exécute une fermeture à la sortie de la portée : le `defer`
  de Go, en bibliothèque, et sans macro (chapitre II.3, `Drop`).

## Choisir son allocateur (1.100)

La nouveauté la plus attendue de Rust 1.100 : l'API des allocateurs, en
gestation depuis 2016 (ticket #32838). Une collection peut désormais être
paramétrée par son allocateur, et un allocateur s'écrire en implémentant le
trait `Allocator`
([`temoins/allocateur.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/allocateur.rs)) :

```rust
    let b = Box::new_in(3490u32, System);
    let mut v: Vec<u32, System> = Vec::with_capacity_in(4, System);
```

```text
-- rustc +1.99.0 --edition 2024 temoins/allocateur.rs
error[E0658]: use of unstable library feature `allocator_api`
 --> temoins/allocateur.rs:2:18
…
  = note: see issue #32838 <https://github.com/rust-lang/rust/issues/32838> for more information
…
-- rustc +stable --edition 2024 temoins/allocateur.rs
-- ./prog
[3490] 8
```

Jusque-là, un programme n'avait qu'un allocateur global
(`#[global_allocator]`, utilisé au chapitre III.4 pour compter les
allocations). Désormais, une requête peut allouer ses objets dans une
**arène** libérée d'un coup à la fin, un tampon réseau dans une mémoire
alignée pour le matériel, un service embarqué dans une zone fixe. Les crates
comme `bumpalo`, qui fournissaient leurs propres collections pour cela,
peuvent s'appuyer sur celles de la bibliothèque standard.

## Ce qu'il faut retenir du chapitre

- **Quinze versions, aucune grande** : de 4 à 22 fonctionnalités de
  bibliothèque par version, 183 en tout ; 1.94 compte 1 251 éléments, presque
  tous des intrinsèques SIMD.
- **Mesurer plutôt que croire** : les attributs `#[stable(since)]` des
  sources, l'avertissement de nightly sur les portes déjà stables, et les
  compilateurs de chaque version.
- **Le langage** : la remontée vers un trait parent (1.86), les `let`
  chaînés (1.88), les gardes `if let` (1.95), le type `!` (1.100), attendu
  dix ans.
- **Le cycle de vie d'une API** : absente, instable derrière une porte, puis
  stable ; son nom peut changer en route.
- **L'API des allocateurs** (1.100) : une collection paramétrée par son
  allocateur, attendue depuis 2016.
