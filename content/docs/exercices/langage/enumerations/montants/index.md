---
title: "VI.6.1 Centimes et quantités"
weight: 1
---

# VI.6.1 Centimes et quantités

*Reprend le chapitre [II.6 Structures, énumérations et filtrage par motif](../../../../langage/enumerations/) · types enveloppes, `Display`, E0308*

## L'énoncé

Avec deux `u64`, inverser le prix et la quantité compilerait, et donnerait le même total par chance : la multiplication est commutative. Avec deux types distincts, l'erreur se voit :

```text
-- rustc --edition 2024 refus/vi06_montants.rs
error[E0308]: arguments to this function are incorrect
  --> refus/vi06_montants.rs:10:17
   |
10 |     let total = total_ligne(Quantite(3), Centimes(3490));
   |                 ^^^^^^^^^^^ -----------  -------------- expected `Quantite`, found `Centimes`
   |                             |
   |                             expected `Centimes`, found `Quantite`
   |
note: function defined here
  --> refus/vi06_montants.rs:5:4
   |
 5 | fn total_ligne(prix: Centimes, quantite: Quantite) -> Centimes {
   |    ^^^^^^^^^^^
help: swap these arguments
   |
10 -     let total = total_ligne(Quantite(3), Centimes(3490));
10 +     let total = total_ligne(Centimes(3490), Quantite(3));
   |
```

Écrire `Centimes(u64)` et `Quantite(u32)`, `total_ligne(prix: Centimes, quantite: Quantite) -> Centimes`, et `Display` pour `Centimes`, qui affiche « 104,70 € ».

## Les tests à faire passer

Ils sont dans [`src/vi06_enumerations/montants.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi06_enumerations/montants.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_et_affichage() {
        let total = total_ligne(Centimes(3490), Quantite(3));
        assert_eq!(total, Centimes(10470));
        assert_eq!(total.to_string(), "104,70 €");
        assert_eq!(Centimes(5).to_string(), "0,05 €");
    }
}
```

{{% details title="Un indice" %}}
`{:02}` complète un nombre par des zéros à gauche jusqu'à deux chiffres : 5 centimes s'écrivent « 0,05 € ».
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::fmt;

/// Un montant en centimes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Centimes(pub u64);

/// Un nombre d'articles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quantite(pub u32);

/// Le total d'une ligne : un prix fois une quantité donne un prix.
pub fn total_ligne(prix: Centimes, quantite: Quantite) -> Centimes {
    Centimes(prix.0 * quantite.0 as u64)
}

impl fmt::Display for Centimes {
    /// « 34,90 € », comme sur le site.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02} €", self.0 / 100, self.0 % 100)
    }
}
```

Les types enveloppes (*newtypes*) ne coûtent rien : `Centimes` a la taille et la représentation d'un `u64`. Mais ils portent le sens : une fonction qui attend un prix refuse une quantité, et le message du compilateur propose même d'inverser les arguments. Ici l'inversion aurait donné le bon total ; avec une remise ou un plafond, elle aurait été un vrai bogue. `Display` place la mise en forme à un seul endroit.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi06_enumerations::montants::
   test vi06_enumerations::montants::tests::total_et_affichage ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
