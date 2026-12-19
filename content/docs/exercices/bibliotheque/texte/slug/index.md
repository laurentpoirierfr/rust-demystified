---
title: "VI.18.3 L'adresse web d'un produit"
weight: 3
---

# VI.18.3 L'adresse web d'un produit

*Reprend le chapitre [III.1 Le texte](../../../../bibliotheque/texte/) · NFD, marques combinantes, `with_capacity`*

## L'énoncé

Écrire `slug(libelle) -> String`, qui transforme « Théière en fonte — 1,2 L » en « theiere-en-fonte-1-2-l » : accents retirés, minuscules, un seul tiret entre deux mots, aucun au début ni à la fin.

## Les tests à faire passer

Ils sont dans [`src/vi18_texte/slug.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi18_texte/slug.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::slug;

    #[test]
    fn des_adresses_propres() {
        assert_eq!(slug("Théière en fonte — 1,2 L"), "theiere-en-fonte-1-2-l");
        assert_eq!(slug("  --Café   moulu!!  "), "cafe-moulu");
        assert_eq!(slug("Œuf à la coque"), "œuf-a-la-coque");
        assert_eq!(slug("!!!"), "");
    }
}
```

{{% details title="Un indice" %}}
`nfd()` décompose « é » en « e » et un accent combinant ; `unicode_normalization::char::is_combining_mark` reconnaît l'accent. Un booléen « tiret en attente » évite les tirets doubles et ceux des bords.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// « Théière en fonte — 1,2 L » devient « theiere-en-fonte-1-2-l » : accents
/// retirés, minuscules, un seul tiret entre deux mots, aucun aux bords.
pub fn slug(libelle: &str) -> String {
    let mut sortie = String::with_capacity(libelle.len());
    let mut tiret = false;
    for c in libelle.nfd().filter(|c| !is_combining_mark(*c)) {
        if c.is_alphanumeric() {
            if tiret && !sortie.is_empty() {
                sortie.push('-');
            }
            tiret = false;
            sortie.extend(c.to_lowercase());
        } else {
            tiret = true;
        }
    }
    sortie
}
```

La décomposition NFD sépare chaque lettre de ses accents, qu'il suffit alors de filtrer. Les autres caractères non alphanumériques (espaces, tiret cadratin, virgule) deviennent un tiret en attente, posé seulement avant le mot suivant : jamais deux à la suite, ni aux bords. `to_lowercase` rend un itérateur, parce qu'une majuscule peut donner plusieurs minuscules : `extend` les ajoute toutes. « Œ » ne se décompose pas : il reste « œ », valide dans une adresse moderne, mais à translittérer (avec une crate comme deunicode) si les adresses doivent rester en ASCII. `with_capacity(libelle.len())` évite les réallocations : le slug n'est jamais plus long que le libellé.

Sortie du script [`demo.sh`](../comparer/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi18_texte::slug::
   test vi18_texte::slug::tests::des_adresses_propres ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Deux textes égaux à l'œil peuvent différer en octets : comparer des clés normalisées (NFC, minuscules, espaces réduits), jamais les saisies brutes.
- Une colonne d'écran n'est ni un octet ni un caractère : `unicode-width` mesure, et on coupe entre deux graphèmes, jamais au milieu.
- NFD sépare la lettre de son accent ; retirer les marques combinantes donne des adresses lisibles, sans toucher aux lettres qui ne se décomposent pas, comme « œ ».
