---
title: "VI.18.1 Deux « Café » différents"
weight: 1
---

# VI.18.1 Deux « Café » différents

*Reprend le chapitre [III.1 Le texte](../../../../bibliotheque/texte/) · NFC, `to_lowercase`, clé de comparaison*

## L'énoncé

Le catalogue reçoit « Café » saisi au clavier (`é` en un point de code) et « Café » importé d'un fournisseur (`e` suivi d'un accent combinant). Écrire `cle(libelle) -> String`, une clé de comparaison qui les rend égaux, insensible à la casse et aux espaces superflus, puis `sans_doublons(libelles) -> Vec<&str>`, qui garde la première apparition de chaque libellé.

## Les tests à faire passer

Ils sont dans [`src/vi18_texte/comparer.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi18_texte/comparer.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const COMPOSE: &str = "Caf\u{e9}"; // « é » en un point de code
    const DECOMPOSE: &str = "Cafe\u{301}"; // « e » suivi de l'accent aigu combinant

    #[test]
    fn deux_formes_d_un_e_accent() {
        assert_ne!(COMPOSE, DECOMPOSE);
        assert_eq!((COMPOSE.len(), DECOMPOSE.len()), (5, 6));
        assert_eq!(cle(COMPOSE), cle(DECOMPOSE));
        assert_eq!(cle("  CAFÉ   moulu "), "café moulu");
    }

    #[test]
    fn doublons_retires() {
        assert_eq!(
            sans_doublons(&[COMPOSE, "Thé", DECOMPOSE, "THÉ"]),
            [COMPOSE, "Thé"]
        );
    }
}
```

{{% details title="Un indice" %}}
`nfc()` de la crate unicode-normalization recompose les caractères. `split_whitespace` puis `join(" ")` réduit les espaces.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use unicode_normalization::UnicodeNormalization;

/// La clé de comparaison d'un libellé : forme normale NFC, minuscules,
/// espaces de bord retirés et espaces intérieurs réduits à un seul.
pub fn cle(libelle: &str) -> String {
    let nfc: String = libelle.nfc().collect();
    nfc.to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Les libellés du catalogue sans doublons, dans l'ordre de première apparition.
pub fn sans_doublons<'a>(libelles: &[&'a str]) -> Vec<&'a str> {
    let mut vus = std::collections::HashSet::new();
    libelles
        .iter()
        .copied()
        .filter(|l| vus.insert(cle(l)))
        .collect()
}
```

Les deux « Café » ont cinq et six octets : `==` les distingue, l'utilisateur non. La forme NFC recompose « e » et l'accent en « é », et les deux clés deviennent identiques. `to_lowercase` vient après : il connaît les règles Unicode (« É » devient « é »), contrairement à `to_ascii_lowercase`. `sans_doublons` garde les libellés d'origine et ne compare que leurs clés : `HashSet::insert` rend `false` pour une clé déjà vue, ce qui en fait un filtre en une ligne.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi18_texte::comparer::
   test vi18_texte::comparer::tests::deux_formes_d_un_e_accent ... ok
   test vi18_texte::comparer::tests::doublons_retires ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
