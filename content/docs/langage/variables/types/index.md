---
title: "II.1.2 Les types et l'inférence"
weight: 2
---

# II.1.2 Les types et l'inférence

## Les types scalaires

| Famille | Types | Par défaut |
|---|---|---|
| entiers signés | `i8`, `i16`, `i32`, `i64`, `i128`, `isize` | `i32` |
| entiers non signés | `u8`, `u16`, `u32`, `u64`, `u128`, `usize` | |
| flottants | `f32`, `f64` | `f64` |
| booléen | `bool` | |
| caractère | `char` : un point de code Unicode | |

`usize` et `isize` ont la taille d'une adresse : 8 octets sur une machine 64
bits. `usize` sert pour les tailles et les indices : `v.len()` rend un
`usize`, et `v[i]` attend un `usize`. Un `char` occupe 4 octets, car il
contient n'importe quel caractère Unicode : `'é'`, `'☕'`. Une chaîne, elle,
n'est pas une suite de `char` mais d'octets UTF-8 (chapitre III.1).

Le programme
[`src/bin/conversions.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/variables/src/bin/conversions.rs)
affiche les tailles. Sortie du script [`demo.sh`](../liaisons/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- tailles en octets
   u8 1  i32 4  u64 8  usize 8  f64 8  bool 1  char 4
   (u32, f64) 16  [u32; 3] 12  () 0
```

## Les types composés

- Un **tuple** regroupe des valeurs de types différents :
  `let ligne: (&str, u32) = ("Moulin", 2);`, lues par `ligne.0` et
  `ligne.1`, ou déstructurées par `let (produit, quantite) = ligne;`.
- Un **tableau** regroupe un nombre **fixe** de valeurs du même type :
  `let stocks: [u32; 3] = [12, 0, 4];`. Sa taille fait partie de son type :
  `[u32; 3]` et `[u32; 4]` sont deux types différents. Pour une taille qui
  varie, il y a `Vec` (chapitre II.11).
- Le **type unité** `()`, le tuple vide, est la valeur de ce qui ne rend rien.
  Il occupe 0 octet.

Le tuple `(u32, f64)` occupe 16 octets, et non 4 + 8 = 12 : le `f64` doit
commencer à une adresse multiple de 8, ce qui laisse 4 octets de
remplissage. Rust peut réordonner les champs d'un tuple ou d'une structure
pour réduire ce remplissage ; ici, il ne le peut pas.

## L'inférence

Le compilateur déduit le type d'une liaison de son utilisation, dans toute la
fonction, et pas seulement de la ligne qui la déclare. `let mut stock = 3;`
est un `i32` par défaut, mais devient un `u32` si `stock` est ensuite passé à
une fonction qui attend un `u32`. Il ne devine pas tout :

```text
-- rustc --edition 2024 refus/inference.rs
error[E0284]: type annotations needed
 --> refus/inference.rs:3:9
  |
3 |     let quantite = "3".parse().unwrap();
  |         ^^^^^^^^       ----- type must be known at this point
…
help: consider giving `quantite` an explicit type
  |
3 |     let quantite: /* Type */ = "3".parse().unwrap();
  |                 ++++++++++++
```

`parse` sait lire un `u8`, un `u32`, un `f64`, une adresse IP… Rien dans le
programme ne dit lequel. On l'indique sur la liaison
(`let quantite: u32 = …`) ou sur l'appel (`"3".parse::<u32>()`). Les
signatures de fonctions, elles, portent toujours leurs types : l'inférence
s'arrête à la frontière d'une fonction, qui reste lisible sans lire son corps.

## Les conversions : `as` et `TryFrom`

Rust ne convertit jamais implicitement un nombre, même sans perte :
additionner un `u8` et un `u32` est une erreur de compilation. La conversion
s'écrit, de deux façons qui ne promettent pas la même chose :

```text
-- conversions avec as : elles n'échouent jamais
   300_i32 as u8   = 44
   -1_i32 as u32   = 4294967295
   34.99_f64 as u32 = 34
   1e20_f64 as u32 = 4294967295
   NaN as u32      = 0
-- conversions avec TryFrom : elles peuvent échouer
   u8::try_from(300_i32)  = Err(TryFromIntError(PosOverflow))
   u32::try_from(-1_i32)  = Err(TryFromIntError(NegOverflow))
   u32::from(200_u8)      = 200
```

- **`as`** rend toujours une valeur, quitte à perdre de l'information. Entre
  entiers, il garde les bits de poids faible : 300 devient 44 (300 − 256), et
  −1 devient le plus grand `u32`. D'un flottant vers un entier, il tronque la
  partie décimale, et **sature** aux bornes du type ; `NaN` devient 0.
- **`TryFrom`** rend un `Result` : la valeur si elle tient, une erreur sinon.
- **`From`** n'existe que pour les conversions sans perte possible, comme
  `u8` vers `u32` ; il ne peut pas échouer.

> [!WARNING]
> `as` est pratique et silencieux. Une quantité de 300 lue dans un `u8`
> devient 44 sans erreur ni avertissement. Pour une valeur qui vient de
> l'extérieur (saisie, fichier, réseau), préférer `try_from`, ou lire
> directement dans le bon type.

Un littéral, lui, est vérifié à la compilation :

```text
-- rustc --edition 2024 refus/litteral.rs
error: literal out of range for `u8`
 --> refus/litteral.rs:3:21
  |
3 |     let stock: u8 = 300;
  |                     ^^^
  |
  = note: the literal `300` does not fit into the type `u8` whose range is `0..=255`
  = note: `#[deny(overflowing_literals)]` on by default
```
