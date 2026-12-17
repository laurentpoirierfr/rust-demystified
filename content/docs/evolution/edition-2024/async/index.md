---
title: "IV.4.3 Closures async et let chaînés"
weight: 3
---

# IV.4.3 Closures `async` et `let` chaînés

## Des closures `async`

Une closure qui rend un futur pouvait s'écrire `|x| async move { … }`, mais
le futur ne pouvait pas **emprunter** à la closure : chaque appel devait
copier ou cloner ce dont il avait besoin. Rust 1.85, la version de l'édition
2024, a stabilisé les vraies closures `async` et les traits `AsyncFn`,
`AsyncFnMut` et `AsyncFnOnce`
([`temoins/closures_async.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/closures_async.rs)) :

```rust
async fn pour_chaque(references: &[&str], f: impl AsyncFn(&str) -> u32) -> u32 {
    let mut total = 0;
    for r in references {
        total += f(r).await;
    }
    total
}
```

```rust
    let prix = async |reference: &str| {
        tarif.iter().find(|(r, _)| *r == reference).map(|(_, p)| *p).unwrap_or(0)
    };
```

La closure emprunte `tarif` à chaque appel, sans copie. Sortie du script
[`demo.sh`](../edition/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 3. closures async et let chaînés
-- rustc +1.84.0 --edition 2024 temoins/closures_async.rs
error: the crate requires edition 2024, but the latest edition supported by this Rust version is 2021
(code de sortie : 1)
-- rustc +1.84.0 --edition 2021 temoins/closures_async.rs
error[E0405]: cannot find trait `AsyncFn` in this scope
…
error[E0658]: async closures are unstable
…
-- rustc +1.85.0 --edition 2021 temoins/closures_async.rs
-- ./prog
total : 3690
```

Rust 1.84 ne connaît pas l'édition 2024, ni les closures `async`. Rust 1.85
les accepte, **en édition 2021** : c'est une fonctionnalité de version, pas
d'édition. L'exécuteur de ce programme tient en dix lignes grâce à
`Waker::noop()` et `pin!`, stabilisés depuis l'exécuteur écrit à la main de
IV.2.3.

## Des `let` chaînés, en 2024 seulement

Enchaîner des motifs et des conditions dans un seul `if`, sans imbriquer
quatre niveaux
([`temoins/chaines.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/chaines.rs)) :

```rust
    if let Some(code) = code
        && let Some(taux) = code.strip_prefix("SOLDES")
        && let Ok(taux) = taux.parse::<u32>()
        && total >= 5000
    {
```

```text
-- rustc +1.87.0 --edition 2024 temoins/chaines.rs
error[E0658]: `let` expressions in this position are unstable
 --> temoins/chaines.rs:3:8
…
  = note: see issue #53667 <https://github.com/rust-lang/rust/issues/53667> for more information
…
-- rustc +1.88.0 --edition 2024 temoins/chaines.rs
-- ./prog
1600 0 0
-- rustc +stable --edition 2021 temoins/chaines.rs
error: let chains are only allowed in Rust 2024 or later
```

Stabilisés dans Rust 1.88, les `let` chaînés sont **réservés à l'édition
2024**, même avec le compilateur d'aujourd'hui. La raison est la page 1 :
ils reposent sur la nouvelle portée des temporaires d'un `if let`. Avec
l'ancienne, un verrou pris dans le premier `let` aurait été tenu jusqu'au
bout de la chaîne, et du `else`. C'est le rare cas d'une fonctionnalité
nouvelle qui dépend d'une édition sans réserver de mot. Le ticket #53667
date de 2018 : sept ans de travail, dont le changement d'édition.

## Ce qu'il faut retenir du chapitre

- **L'édition 2024** (Rust 1.85) rend visible ce qui était implicite.
- **`unsafe` là où il faut** : `unsafe extern`, `#[unsafe(no_mangle)]`,
  `set_var` devenu `unsafe` ; `cargo fix` les écrit, avec un FIXME à
  auditer.
- **Les temporaires d'un `if let`** sont détruits avant le `else` : le
  verrou tenu en 2021 est libéré en 2024.
- **`impl Trait` capture toutes les durées de vie** : plus de `+ '_` ;
  `use<>` quand il faut en capturer moins.
- **Closures `async`** (Rust 1.85) : une fonctionnalité de version,
  disponible aussi en 2021.
- **`let` chaînés** (Rust 1.88) : réservés à l'édition 2024, parce qu'ils
  dépendent de la nouvelle portée des temporaires.
