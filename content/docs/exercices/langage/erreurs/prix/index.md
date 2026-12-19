---
title: "VI.7.1 Un prix illisible"
weight: 1
---

# VI.7.1 Un prix illisible

*Reprend le chapitre [II.7 La gestion des erreurs](../../../../langage/erreurs/) · énumération d'erreurs, `Display`, `Error`, `#[must_use]`*

## L'énoncé

Un import qui ignore l'erreur annonce « import terminé » même quand rien n'a été lu. `Result` est marqué `#[must_use]` : le compilateur avertit, et refuse avec le lint en `deny`, comme ici :

```text
-- rustc --edition 2024 refus/vi07_prix.rs
error: unused `Result` that must be used
 --> refus/vi07_prix.rs:9:5
  |
9 |     importer_prix("trente");
  |     ^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: this `Result` may be an `Err` variant, which should be handled
note: the lint level is defined here
 --> refus/vi07_prix.rs:2:9
  |
2 | #![deny(unused_must_use)]
  |         ^^^^^^^^^^^^^^^
help: use `let _ = ...` to ignore the resulting value
  |
9 |     let _ = importer_prix("trente");
  |     +++++++
```

Écrire une énumération `ErreurPrix` (vide, illisible, trop de décimales) avec `Display` et `std::error::Error`, et `lire_prix(texte: &str) -> Result<u64, ErreurPrix>`, qui lit « 34,90 », « 34.9 » ou « 34 » en centimes.

## Les tests à faire passer

Ils sont dans [`src/vi07_erreurs/prix.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi07_erreurs/prix.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_formes_acceptees() {
        assert_eq!(lire_prix("34,90"), Ok(3490));
        assert_eq!(lire_prix(" 34.9 "), Ok(3490));
        assert_eq!(lire_prix("34"), Ok(3400));
        assert_eq!(lire_prix("0,05"), Ok(5));
    }

    #[test]
    fn chaque_refus_a_sa_raison() {
        assert_eq!(lire_prix(""), Err(ErreurPrix::Vide));
        assert_eq!(
            lire_prix("34,905"),
            Err(ErreurPrix::TropDeDecimales("34,905".into()))
        );
        assert_eq!(
            lire_prix("trente"),
            Err(ErreurPrix::Illisible("trente".into()))
        );
        assert_eq!(
            lire_prix("-3").unwrap_err().to_string(),
            "prix illisible : \"-3\""
        );
    }
}
```

{{% details title="Un indice" %}}
`split_once([',', '.'])` coupe au premier séparateur, l'un ou l'autre. Une seule décimale (« 34,9 ») vaut des dizaines de centimes.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::fmt;

/// Pourquoi un texte n'est pas un prix.
#[derive(Debug, PartialEq)]
pub enum ErreurPrix {
    Vide,
    Illisible(String),
    TropDeDecimales(String),
}

impl fmt::Display for ErreurPrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErreurPrix::Vide => write!(f, "prix vide"),
            ErreurPrix::Illisible(t) => write!(f, "prix illisible : {t:?}"),
            ErreurPrix::TropDeDecimales(t) => write!(f, "plus de deux décimales : {t:?}"),
        }
    }
}

impl std::error::Error for ErreurPrix {}

/// « 34,90 », « 34.9 » ou « 34 » en centimes.
pub fn lire_prix(texte: &str) -> Result<u64, ErreurPrix> {
    let texte = texte.trim();
    if texte.is_empty() {
        return Err(ErreurPrix::Vide);
    }
    let illisible = || ErreurPrix::Illisible(texte.to_string());
    let (euros, centimes) = texte.split_once([',', '.']).unwrap_or((texte, ""));
    if centimes.len() > 2 {
        return Err(ErreurPrix::TropDeDecimales(texte.to_string()));
    }
    let euros: u64 = euros.parse().map_err(|_| illisible())?;
    let centimes: u64 = match centimes.len() {
        0 => 0,
        1 => centimes.parse::<u64>().map_err(|_| illisible())? * 10,
        _ => centimes.parse().map_err(|_| illisible())?,
    };
    Ok(euros * 100 + centimes)
}
```

Chaque variante dit une raison différente, et porte le texte fautif : le message final cite ce que l'utilisateur a écrit. `map_err` traduit l'erreur de `parse`, qui ne sait rien des prix, en erreur du domaine. Le refus initial rappelle que `let _ = importer_prix(…)` est la seule façon d'ignorer un `Result` : un choix écrit, visible en revue, et non un oubli.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi07_erreurs::prix::
   test vi07_erreurs::prix::tests::chaque_refus_a_sa_raison ... ok
   test vi07_erreurs::prix::tests::les_formes_acceptees ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
