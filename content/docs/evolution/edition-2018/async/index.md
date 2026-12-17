---
title: "IV.2.3 async et await"
weight: 3
---

# IV.2.3 `async` et `await`

## Deux mots réservés d'avance

L'édition 2018 a réservé `async`, `await`, `dyn` et `try` (IV.1.3) avant que
les fonctionnalités correspondantes soient prêtes. Réserver un mot casse le
code qui l'utilisait comme nom ; cela ne pouvait se faire qu'à un changement
d'édition, et la suivante était prévue trois ans plus tard. On a donc
réservé large.

`async`/`await` ont été stabilisés un an après, dans Rust 1.39 (novembre
2019). Le programme suivant définit deux fonctions `async` et les exécute
avec un exécuteur minimal écrit à la main, sans crate, pour compiler avec un
compilateur de 2019
([`temoins/attendre.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/attendre.rs)) :

```rust
async fn prix(reference: &str) -> u32 {
    if reference == "CAF-0042" { 3490 } else { 200 }
}

async fn total() -> u32 {
    prix("CAF-0042").await + prix("FIL-0007").await
}
```

Sortie du script [`demo.sh`](../modules/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. async et await
-- rustc +1.38.0 --edition 2018 temoins/attendre.rs
error[E0658]: async fn is unstable
  --> temoins/attendre.rs:23:1
…
   = note: for more information, see https://github.com/rust-lang/rust/issues/50547
…
-- rustc +1.39.0 --edition 2018 temoins/attendre.rs
-- ./prog
total : 3690
```

Rust 1.38 refuse (E0658, une fonctionnalité instable), Rust 1.39 accepte.
`.await` est un **suffixe**, comme `?` : `prix(…).await?` se lit de gauche à
droite, là où `await prix(…)` en préfixe aurait demandé des parenthèses dès
qu'on enchaîne. Le choix a été longuement débattu (le ticket #50547 en
garde la trace) ; c'est la même logique que pour `?`.

## Jamais en 2015

En édition 2015, `async` et `await` ne sont pas des mots réservés : une
variable peut s'appeler `async`. Les y introduire casserait ce code. Ils n'y
sont donc **jamais** arrivés, même avec le compilateur d'aujourd'hui :

```text
-- rustc +stable --edition 2015 temoins/attendre.rs
error[E0670]: `async fn` is not permitted in Rust 2015
  --> temoins/attendre.rs:23:1
   |
23 | async fn prix(reference: &str) -> u32 {
   | ^^^^^ to use `async fn`, switch to Rust 2018 or later
…
error[E0609]: no field `await` on type `impl Future<Output = u32>`
  --> temoins/attendre.rs:28:22
…
   = note: to `.await` a `Future`, switch to Rust 2018 or later
```

En 2015, `.await` est lu comme l'accès à un champ nommé `await`. Le
compilateur reconnaît l'intention et indique l'édition à choisir. Une crate
2015 peut pourtant utiliser une bibliothèque asynchrone écrite en 2018 : les
futurs sont des types ordinaires, que seule la syntaxe `async`/`.await`
exige l'édition récente.

## Ce qu'il faut retenir du chapitre

- **L'édition 2018** (Rust 1.31) : la première, choisie crate par crate dans
  `Cargo.toml`.
- **Des chemins unifiés** : `crate::`, `self::`, `super::` ou le nom d'une
  crate ; plus d'`extern crate`. En 2018, l'ancien chemin est refusé
  (E0432), avec la correction.
- **`cargo fix --edition`** migre mécaniquement : chemins, paramètres
  anonymes, mots devenus réservés (`r#async`, `r#try`). Puis on change
  l'édition, on compile, on teste.
- **NLL** : un emprunt finit à sa dernière utilisation. Quatre erreurs en
  2015 avec Rust 1.31, aucune en 2018 ; étendues ensuite à 2015, car elles
  ne cassaient rien.
- **Une édition sert de point d'entrée** : ce qui ne casse rien rejoint
  toutes les éditions, seul ce qui casse leur reste propre.
- **`async`/`await`** : réservés en 2018, stabilisés en 1.39, jamais en 2015
  (E0670).
