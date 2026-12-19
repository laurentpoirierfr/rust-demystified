---
title: "VI.16.2 Les types d'unités"
weight: 2
---

# VI.16.2 Les types d'unités

*Reprend le chapitre [II.16 Les macros](../../../../langage/macros/) · `$nom:ident`, génération de types*

## L'énoncé

Les produits se vendent en grammes, en millilitres ou à la pièce. Écrire une macro `unites!` qui, pour chaque `Nom => "symbole"`, génère un type enveloppe `Nom(u32)`, son addition et son affichage « 750 g », puis l'appeler pour les trois unités.

## Les tests à faire passer

Ils sont dans [`src/vi16_macros/unites.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi16_macros/unites.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trois_types_distincts() {
        assert_eq!((Grammes(250) + Grammes(500)).to_string(), "750 g");
        assert_eq!(Millilitres(330).to_string(), "330 ml");
        assert_eq!(Pieces(6).to_string(), "6 pièces");
        // `Grammes(1) + Millilitres(1)` ne compile pas : ce sont deux types.
    }
}
```

{{% details title="Un indice" %}}
`$nom:ident` capture un identifiant, utilisable comme nom de type dans `pub struct $nom(pub u32);` et dans les `impl`.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::fmt;
use std::ops::Add;

/// Pour chaque unité : le type enveloppe, l'addition, et l'affichage avec son symbole.
macro_rules! unites {
    ($($nom:ident => $symbole:literal),+ $(,)?) => {
        $(
            #[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
            pub struct $nom(pub u32);

            impl Add for $nom {
                type Output = $nom;
                fn add(self, autre: $nom) -> $nom {
                    $nom(self.0 + autre.0)
                }
            }

            impl fmt::Display for $nom {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    write!(f, "{} {}", self.0, $symbole)
                }
            }
        )+
    };
}

unites! {
    Grammes => "g",
    Millilitres => "ml",
    Pieces => "pièces",
}
```

Trois fois le même code, écrit une fois : la macro génère trois types et six implémentations. Ce sont de vrais types distincts, que le compilateur refuse de mélanger, comme les centimes et les quantités de l'exercice VI.6.1. Une macro de dérivation (`#[derive(Unite)]`) ferait le même travail avec une syntaxe plus familière, mais demanderait une crate à part de type `proc-macro` (chapitre II.16) : pour une répétition locale, `macro_rules!` suffit.

Sortie du script [`demo.sh`](../catalogue/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi16_macros::unites::
   test vi16_macros::unites::tests::trois_types_distincts ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
