---
title: "VI.7.2 Propager sans perdre la cause"
weight: 2
---

# VI.7.2 Propager sans perdre la cause

*Reprend le chapitre [II.7 La gestion des erreurs](../../../../langage/erreurs/) · `?`, `From`, `source()`*

## L'énoncé

Écrire `ErreurLigne` (nombre de champs, quantité illisible avec l'erreur de `parse`, prix illisible avec l'`ErreurPrix`) et `lire_ligne(ligne: &str) -> Result<(String, u32, u64), ErreurLigne>`, qui utilise `?` sans `map_err`. Écrire aussi `raconter(e: &dyn Error) -> String`, qui met bout à bout le message et toutes ses causes.

## Les tests à faire passer

Ils sont dans [`src/vi07_erreurs/propagation.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi07_erreurs/propagation.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_ligne_valide() {
        assert_eq!(
            lire_ligne("CAF-0042;3;34,90").unwrap(),
            ("CAF-0042".to_string(), 3, 3490)
        );
    }

    #[test]
    fn la_cause_est_gardee() {
        let e = lire_ligne("CAF-0042;trois;34,90").unwrap_err();
        assert!(matches!(e, ErreurLigne::Quantite(_)));
        assert_eq!(
            raconter(&e),
            "quantité illisible : invalid digit found in string"
        );
        let e = lire_ligne("CAF-0042;3;34,905").unwrap_err();
        assert_eq!(
            raconter(&e),
            "prix illisible : plus de deux décimales : \"34,905\""
        );
        assert_eq!(
            raconter(&lire_ligne("CAF-0042;3").unwrap_err()),
            "3 champs attendus, 2 trouvés"
        );
    }
}
```

{{% details title="Un indice" %}}
`?` appelle `From::from` sur l'erreur : implémenter `From<ParseIntError>` et `From<ErreurPrix>` pour `ErreurLigne`. `Error::source` rend la cause ; `raconter` boucle tant qu'il y en a une.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

use super::prix::{ErreurPrix, lire_prix};

/// Pourquoi une ligne « référence;quantité;prix » est refusée.
#[derive(Debug)]
pub enum ErreurLigne {
    Champs(usize),
    Quantite(ParseIntError),
    Prix(ErreurPrix),
}

impl fmt::Display for ErreurLigne {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErreurLigne::Champs(n) => write!(f, "3 champs attendus, {n} trouvés"),
            ErreurLigne::Quantite(_) => write!(f, "quantité illisible"),
            ErreurLigne::Prix(_) => write!(f, "prix illisible"),
        }
    }
}

impl Error for ErreurLigne {
    /// La cause, pour qui veut remonter la chaîne.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ErreurLigne::Champs(_) => None,
            ErreurLigne::Quantite(e) => Some(e),
            ErreurLigne::Prix(e) => Some(e),
        }
    }
}

impl From<ParseIntError> for ErreurLigne {
    fn from(e: ParseIntError) -> Self {
        ErreurLigne::Quantite(e)
    }
}

impl From<ErreurPrix> for ErreurLigne {
    fn from(e: ErreurPrix) -> Self {
        ErreurLigne::Prix(e)
    }
}

/// Une ligne de commande : référence, quantité, prix unitaire en centimes.
pub fn lire_ligne(ligne: &str) -> Result<(String, u32, u64), ErreurLigne> {
    let champs: Vec<&str> = ligne.split(';').collect();
    let [reference, quantite, prix] = champs[..] else {
        return Err(ErreurLigne::Champs(champs.len()));
    };
    let quantite: u32 = quantite.trim().parse()?;
    let prix = lire_prix(prix)?;
    Ok((reference.trim().to_string(), quantite, prix))
}

/// Le message et toutes ses causes, sur une ligne.
pub fn raconter(e: &dyn Error) -> String {
    let mut texte = e.to_string();
    let mut cause = e.source();
    while let Some(c) = cause {
        texte += &format!(" : {c}");
        cause = c.source();
    }
    texte
}
```

Grâce aux deux `From`, `parse()?` et `lire_prix(prix)?` convertissent leur erreur en `ErreurLigne` sans rien écrire au point d'appel. L'erreur d'origine n'est pas perdue : elle est gardée dans la variante, et `source()` la rend. Le message de `ErreurLigne` ne la recopie pas (« quantité illisible », pas « quantité illisible : invalid digit… ») : c'est à `raconter` de dérouler la chaîne, sinon chaque niveau répéterait la cause. Le motif `let [reference, quantite, prix] = champs[..] else` vérifie le nombre de champs et les nomme en une ligne.

Sortie du script [`demo.sh`](../prix/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi07_erreurs::propagation::
   test vi07_erreurs::propagation::tests::la_cause_est_gardee ... ok
   test vi07_erreurs::propagation::tests::une_ligne_valide ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
