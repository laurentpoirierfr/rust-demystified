---
title: "VI.7.3 Avec thiserror"
weight: 3
---

# VI.7.3 Avec thiserror

*Reprend le chapitre [II.7 La gestion des erreurs](../../../../langage/erreurs/) · `#[derive(Error)]`, `#[error]`, `#[source]`*

## L'énoncé

Écrire `ErreurImport` avec thiserror (fichier vide, ou ligne fautive avec son numéro et son `ErreurLigne`), et `importer(texte: &str) -> Result<Vec<(String, u32, u64)>, ErreurImport>`, qui rend toutes les lignes ou la première erreur.

## Les tests à faire passer

Ils sont dans [`src/vi07_erreurs/avec_thiserror.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi07_erreurs/avec_thiserror.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::super::propagation::raconter;
    use super::*;

    #[test]
    fn tout_ou_la_premiere_erreur() {
        assert_eq!(
            importer("CAF-0042;3;34,90\nTHE-0007;1;45,90\n")
                .unwrap()
                .len(),
            2
        );
        let e = importer("CAF-0042;3;34,90\nTHE-0007;un;45,90\n").unwrap_err();
        assert_eq!(
            raconter(&e),
            "ligne 2 : quantité illisible : invalid digit found in string"
        );
    }

    #[test]
    fn fichier_vide() {
        assert!(matches!(importer("\n  \n"), Err(ErreurImport::Vide)));
    }
}
```

{{% details title="Un indice" %}}
`#[error("ligne {numero}")]` écrit `Display` avec les champs de la variante ; `#[source]` désigne la cause. `collect()` sur un itérateur de `Result` donne un `Result<Vec<_>, _>` qui s'arrête à la première erreur.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use super::propagation::{ErreurLigne, lire_ligne};

/// Pourquoi un fichier de commande est refusé. thiserror écrit `Display`,
/// `Error::source` et les `From` à partir des attributs.
#[derive(Debug, thiserror::Error)]
pub enum ErreurImport {
    #[error("fichier vide")]
    Vide,
    #[error("ligne {numero}")]
    Ligne {
        numero: usize,
        #[source]
        cause: ErreurLigne,
    },
}

/// Toutes les lignes, ou la première erreur avec son numéro de ligne.
pub fn importer(texte: &str) -> Result<Vec<(String, u32, u64)>, ErreurImport> {
    let lignes: Vec<&str> = texte.lines().filter(|l| !l.trim().is_empty()).collect();
    if lignes.is_empty() {
        return Err(ErreurImport::Vide);
    }
    lignes
        .iter()
        .enumerate()
        .map(|(i, l)| {
            lire_ligne(l).map_err(|cause| ErreurImport::Ligne {
                numero: i + 1,
                cause,
            })
        })
        .collect()
}
```

thiserror génère exactement ce que l'exercice précédent écrivait à la main : `Display` depuis `#[error]`, `source()` depuis `#[source]`. Ce n'est qu'une macro de dérivation : `ErreurImport` reste une énumération ordinaire, que l'appelant peut filtrer (`matches!(…, ErreurImport::Vide)`), et la bibliothèque n'apparaît pas dans l'API publique. `collect::<Result<Vec<_>, _>>()` arrête l'import à la première ligne fautive. Un programme, lui, utiliserait anyhow pour raconter l'erreur sans la filtrer (chapitre II.7).

Sortie du script [`demo.sh`](../prix/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi07_erreurs::avec_thiserror::
   test vi07_erreurs::avec_thiserror::tests::fichier_vide ... ok
   test vi07_erreurs::avec_thiserror::tests::tout_ou_la_premiere_erreur ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Une erreur est une valeur : une énumération dit **pourquoi**, `Display` le raconte, et le compilateur refuse qu'un `Result` soit ignoré sans le dire (`let _ =`).
- `?` propage en convertissant par `From` ; `source()` garde la cause, et une boucle sur la chaîne raconte tout l'enchaînement.
- thiserror écrit `Display`, `source` et `From` à partir d'attributs : même résultat, moins de code, et rien dans l'API publique.
