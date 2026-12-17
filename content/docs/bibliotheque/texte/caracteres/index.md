---
title: "III.1.1 Caractères, graphèmes, normalisation"
weight: 1
---

# III.1.1 Caractères, graphèmes, normalisation

## Deux « Café » différents

Un « é » s'écrit de deux façons en Unicode : un seul point de code,
U+00E9 (forme **précomposée**), ou un « e » suivi de l'accent aigu
combinant U+0301 (forme **décomposée**). Les claviers produisent la
première ; certains systèmes de fichiers (macOS) et certains copier-coller
la seconde. À l'écran, rien ne les distingue
([`src/bin/caracteres.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/texte/src/bin/caracteres.rs)).
Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. caractères, graphèmes, normalisation
-- cargo run --release --bin caracteres
-- « Café » et « Café »
   composé     5 octets ·  4 char ·  4 graphèmes · ["U+0043", "U+0061", "U+0066", "U+00E9"]
   décomposé   6 octets ·  5 char ·  4 graphèmes · ["U+0043", "U+0061", "U+0066", "U+0065", "U+0301"]
   égaux ? false
   après NFC : égaux ? true
   clé de recherche : "café" et "café"
```

`==` compare les octets : les deux chaînes sont différentes. Une recherche
de « Café » dans le catalogue ne trouverait pas le produit importé.
La **normalisation** ramène toutes les formes équivalentes à une seule :
**NFC** compose (U+00E9), **NFD** décompose. La bibliothèque standard ne la
fournit pas ; la crate `unicode-normalization` le fait
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/texte/src/lib.rs)) :

```rust
pub fn cle(libelle: &str) -> String {
    libelle.nfc().collect::<String>().to_lowercase()
}
```

La règle : normaliser en NFC **à l'entrée** (formulaire, import), une fois,
et comparer ensuite des chaînes normalisées. Les bases de données le
permettent aussi (`normalize()` dans PostgreSQL).

## `char` n'est pas un caractère affiché

Un `char` Rust est un **point de code** Unicode, sur 4 octets. Ce que le
lecteur voit comme un caractère, un **graphème**, peut en contenir
plusieurs :

```text
-- graphèmes
   drapeau     8 octets ·  2 char ·  1 graphèmes · ["U+1F1EB", "U+1F1F7"]
   famille    18 octets ·  5 char ·  1 graphèmes · ["U+1F468", "U+200D", "U+1F469", "U+200D", "U+1F467"]
   « Café » inversé par char : « ́efaC », par graphème : « éfaC »
```

Le drapeau français est deux lettres régionales ; la famille, trois
personnes reliées par des « liants » invisibles. Inverser « Café » décomposé
par `char` détache l'accent de son « e » et le pose sur rien. La crate
`unicode-segmentation` découpe en graphèmes : c'est elle qu'il faut pour
tronquer un libellé à 20 caractères affichés sans couper un émoji en deux.

| Unité | Rust | Pour |
|---|---|---|
| octet | `len()`, `as_bytes()`, tranches `&s[a..b]` | stockage, réseau, positions |
| point de code | `char`, `chars()` | analyse caractère par caractère |
| graphème | crate `unicode-segmentation` | ce que voit le lecteur : tronquer, compter, inverser |

## Octets et UTF-8

Un `char` n'est pas un octet, et une suite d'octets n'est pas une chaîne
tant qu'on n'a pas vérifié qu'elle est en UTF-8 valide :

```text
-- rustc --edition 2024 refus/char_octet.rs
error[E0308]: mismatched types
 --> refus/char_octet.rs:4:24
  |
4 |     let initiale: u8 = 'É';
  |                   --   ^^^ expected `u8`, found `char`
  |                   |
  |                   expected due to this

error[E0277]: the trait bound `String: From<Vec<{integer}>>` is not satisfied
 --> refus/char_octet.rs:6:23
  |
6 |     let nom: String = String::from(octets);
  |                       ^^^^^^ the trait `From<Vec<{integer}>>` is not implemented for `String`
```

La conversion passe par `String::from_utf8`, qui vérifie et peut échouer,
ou `from_utf8_lossy`, qui remplace les octets invalides par « � » :

```text
-- octets et UTF-8
   String::from_utf8([43, 61, 66, C3]) = Err(FromUtf8Error { bytes: [67, 97, 102, 195], error: Utf8Error { valid_up_to: 3, error_len: None } })
   String::from_utf8_lossy(…) = "Caf�"
   'é'.len_utf8() = 2, 'é' as u32 = 233, char::from_u32(0xE9) = Some('é')
```

L'erreur dit où le texte cesse d'être valide : après 3 octets, sur un
caractère coupé. Un fichier importé dans un autre encodage (Latin-1,
Windows-1252) échoue ici, au lieu de produire des « Ã© » plus loin. Pour
le convertir, la crate `encoding_rs`.

## La casse

```text
-- casse
   Straße    majuscules STRASSE    minuscules straße
   ǆemper    majuscules ǄEMPER     minuscules ǆemper
   İstanbul  majuscules İSTANBUL   minuscules i̇stanbul
   ΣΟΦΟΣ     majuscules ΣΟΦΟΣ      minuscules σοφος
   'ß'.to_uppercase() rend 2 caractères
   eq_ignore_ascii_case("CAFÉ", "café") = false
   to_lowercase("CAFÉ") == "café" : true
```

- `to_uppercase` et `to_lowercase` appliquent les règles Unicode : « ß »
  devient « SS » (deux caractères : la longueur change), et le sigma final
  grec devient « ς ».
- Le « İ » turc devient « i » suivi d'un point combinant : les règles ne
  dépendent pas de la langue, et un « i » turc correct demande une
  bibliothèque de localisation.
- `eq_ignore_ascii_case` ne connaît que l'ASCII : « É » et « é » sont pour
  elle différents. Elle est rapide, et juste pour des codes (`REF-001`), pas
  pour des libellés.
