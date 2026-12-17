---
title: "II.7.1 Result ou panique"
weight: 1
---

# II.7.1 `Result` ou panique

## Deux sortes d'échec

| | Une erreur attendue | Un bug |
|---|---|---|
| exemple | le client saisit « dix » au lieu de 10, la carte est refusée | un indice hors du tableau, un invariant violé |
| qui doit réagir | l'appelant : refuser, réessayer, prévenir le client | le développeur : corriger le code |
| en Rust | une valeur `Result<T, E>`, rendue | une **panique** : le fil d'exécution s'arrête |

Une erreur attendue fait partie du métier : elle a sa place dans les types,
pour que le compilateur oblige à la traiter. Un bug n'a pas de traitement
raisonnable à l'exécution : continuer avec un état faux serait pire que
s'arrêter.

```rust
pub enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Result` n'est qu'une énumération de la bibliothèque standard, comme
`Option` (chapitre II.6). Rien de magique : on le lit par filtrage par motif,
ou par ses méthodes.

## `unwrap` et `expect` : transformer une erreur en panique

`unwrap()` rend la valeur d'un `Ok`, et panique sur un `Err`. `expect(…)`
fait la même chose avec un message
([`src/bin/panique.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/erreurs/src/bin/panique.rs)) :

```rust
let saisie = std::env::args().nth(1).unwrap_or_default();
let quantite: u32 = saisie.parse().expect("la quantité doit être un entier");
```

Le script [`demo.sh`](demo.sh) le lance avec « deux ». Sortie :
[`resultats.txt`](resultats.txt).

```text
== 1. Result ou panique
-- cargo run --bin panique -- deux

thread 'main' (…) panicked at erreurs/src/bin/panique.rs:5:40:
la quantité doit être un entier: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
(code de sortie : 101)
```

Le programme s'arrête, avec le fichier, la ligne, le message et l'erreur
d'origine. Pour une saisie du client, c'est le mauvais choix : une faute de
frappe ne doit pas arrêter la boutique. `unwrap` et `expect` ont leur place
dans trois cas :

- les **tests**, où une panique fait échouer le test, ce qu'on veut ;
- les **prototypes**, en attendant de traiter l'erreur ;
- quand l'erreur est **impossible** et qu'on peut le justifier : une
  expression régulière écrite en dur, un `Mutex` jamais empoisonné. `expect`
  dit alors pourquoi : `expect("le motif est une constante valide")`.

> [!TIP]
> Dans du code de production, un `unwrap()` sans explication est à
> considérer comme un bug latent. Clippy peut l'interdire
> (`clippy::unwrap_used`, désactivé par défaut) dans les projets qui le
> souhaitent.

## Un `Result` ne s'ignore pas par mégarde

Appeler une fonction qui rend un `Result` et ne rien faire du résultat
déclenche un avertissement
([`refus/ignore.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/erreurs/refus/ignore.rs)) :

```text
-- rustc --edition 2024 refus/ignore.rs
warning: unused `Result` that must be used
 --> refus/ignore.rs:7:5
  |
7 |     payer(25_000);
  |     ^^^^^^^^^^^^^
  |
  = note: this `Result` may be an `Err` variant, which should be handled
  = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: use `let _ = ...` to ignore the resulting value
```

Le programme compile, mais avec ce message : le paiement a peut-être échoué,
et la commande part quand même. En Go, ignorer l'erreur rendue par
`payer(…)` est silencieux. En Rust, l'ignorer volontairement s'écrit, et se
voit : `let _ = payer(25_000);`. Avec `-D warnings` en intégration continue
([chapitre I.6](../../../decouvrir/outils-cargo/qualite/)), l'avertissement
devient une erreur.
