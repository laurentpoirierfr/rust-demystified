---
title: "V.9.1 La disposition en mémoire"
weight: 1
---

# V.9.1 La disposition en mémoire

## L'ordre des champs

Une ligne de commande, avec ses champs dans l'ordre où on les a écrits
([`src/bin/disposition.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/coulisses/src/bin/disposition.rs)) :

```rust
struct Ligne {
    quantite: u8,
    prix_centimes: u64,
    remise_pourcent: u16,
    produit: u32,
}
```

15 octets utiles. Mais chaque champ doit commencer à une adresse multiple
de son **alignement** (8 pour un `u64`, 4 pour un `u32`) : le
processeur lit plus vite, ou ne sait lire que, des valeurs bien alignées.
Le macro `offset_of!` dit où chaque champ est rangé. Sortie du script
[`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- une ligne de commande : u8, u64, u16, u32 (15 octets utiles)
   Ligne   taille 16, alignement 8 : quantite à 14, prix_centimes à  0, remise_pourcent à 12, produit à  8
   LigneC  taille 24, alignement 8 : quantite à  0, prix_centimes à  8, remise_pourcent à 16, produit à 20
```

En Rust, le compilateur **réordonne** les champs, du plus aligné au moins
aligné : `u64`, `u32`, `u16`, `u8`, et un seul octet perdu à la
fin. Avec `#[repr(C)]`, il garde l'ordre écrit, comme en C : 7 octets de
remplissage après `quantite` pour aligner le `u64`, et 9 octets perdus
en tout. `repr(C)` est **la** disposition garantie : c'est celle qu'il
faut pour échanger une structure avec du C (chapitre II.17), et seulement
dans ce cas. Pour 10 millions de lignes en mémoire, l'écart fait 80 Mo.

## Les niches

`Option<T>` doit distinguer `None` de `Some(valeur)`. Il faut un
discriminant… sauf si `T` a des valeurs **interdites**, qu'on peut
utiliser pour coder `None` : une **niche**.

```text
-- des niches : Option sans octet de plus
   &Produit                      8 octets
   Option<&Produit>              8 octets
   Box<Produit>                  8 octets
   Option<Box<Produit>>          8 octets
   String                       24 octets
   Option<String>               24 octets
   NonZeroU32                    4 octets
   Option<NonZeroU32>            4 octets
   u32                           4 octets
   Option<u32>                   8 octets
```

Une référence et un `Box` ne sont jamais nuls : `None` est le pointeur
nul, et `Option<&T>` a exactement la forme d'un pointeur C qui peut être
nul. C'est **garanti** par le langage, et c'est ce qui rend les `Option`
gratuits en Rust, là où d'autres langages paient une boîte ou un booléen
de plus. Un `String` contient une capacité qui ne dépasse jamais
`isize::MAX` : une niche. Un `u32`, lui, accepte toutes les valeurs
de ses 32 bits : `Option<u32>` ajoute un discriminant, et l'alignement
porte le tout à 8 octets. D'où `NonZeroU32`, pour un identifiant qui ne
vaut jamais zéro.

```text
   bool                          1 octets
   Option<bool>                  1 octets
   Option<Option<bool>>          1 octets
   char                          4 octets
   Option<char>                  4 octets
   Etat                          1 octets
   Option<Etat>                  1 octets
-- l'octet d'un bool et de ses Option
   Some(false) 0, Some(true) 1, None 2, Some(None) 2, None (Option<Option<bool>>) 255
```

Un `bool` occupe un octet mais n'utilise que 0 et 1 : 254 niches. Un
`char` s'arrête à 0x10FFFF. Une enum de quatre états en utilise 4 sur
256. Le dernier résultat montre que le choix appartient au compilateur :
`None` vaut 2 dans un `Option<bool>`, et 255 dans un
`Option<Option<bool>>`. Lire ces octets demande `transmute` : un
programme qui en dépendrait serait faux à la prochaine version.

## La taille d'une enum

Pour une enum avec des données, la chaîne nightly a une option qui détaille
la disposition choisie :

```rust
pub enum Paiement {
    Carte { numero: [u8; 16], expiration: u16 },
    Virement { iban: String },
    Especes,
}
```

```text
-- rustc +nightly -Zprint-type-sizes rustc/tailles.rs
   print-type-size type: `Paiement`: 32 bytes, alignment: 8 bytes
   print-type-size     discriminant: 2 bytes
   print-type-size     variant `Virement`: 30 bytes
   print-type-size         padding: 6 bytes
   print-type-size         field `.iban`: 24 bytes, alignment: 8 bytes
   print-type-size     variant `Carte`: 18 bytes
   print-type-size         field `.expiration`: 2 bytes
   print-type-size         field `.numero`: 16 bytes
   print-type-size     variant `Especes`: 0 bytes
```

Une enum a la taille de sa **plus grande variante**, plus le discriminant,
arrondie à l'alignement : 32 octets, même pour `Especes`, qui ne contient
rien. Une variante très grande rend toutes les autres coûteuses : clippy le
signale (`large_enum_variant`), et le remède est d'en mettre le contenu
dans un `Box`. Ici, le discriminant occupe 2 octets : le champ suivant de
`Carte` est aligné sur 2, l'octet de plus ne coûte rien.
