---
title: "VI.12.1 Les règles de port offert"
weight: 1
---

# VI.12.1 Les règles de port offert

*Reprend le chapitre [II.12 Les pointeurs intelligents](../../../../langage/pointeurs/) · `Box`, type récursif, E0072*

## L'énoncé

Les règles de livraison gratuite se combinent : « dès 50 €, ou dès 30 € pour le thé, sauf la vaisselle ». Une règle composée contient donc des règles :

```text
-- rustc --edition 2024 refus/vi12_regles.rs
error[E0072]: recursive type `Regle` has infinite size
 --> refus/vi12_regles.rs:2:1
  |
2 | enum Regle {
  | ^^^^^^^^^^
3 |     MontantMin(u64),
4 |     Et(Regle, Regle),
  |        ----- recursive without indirection
  |
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
4 |     Et(Box<Regle>, Regle),
  |        ++++     +
```

Écrire l'énumération `Regle` (montant minimal, catégorie présente, et, ou, non), les méthodes `et` et `ou` qui combinent deux règles, et `evaluer(&self, panier: &Panier) -> bool`.

## Les tests à faire passer

Ils sont dans [`src/vi12_pointeurs/regles.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi12_pointeurs/regles.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_offert() {
        // Dès 50 €, ou dès 30 € pour le thé, sauf la vaisselle.
        let regle = Regle::MontantMin(5000)
            .ou(Regle::MontantMin(3000).et(Regle::Categorie("thé")))
            .et(Regle::Non(Box::new(Regle::Categorie("vaisselle"))));
        let panier = |montant_centimes, categories| Panier {
            montant_centimes,
            categories,
        };
        assert!(regle.evaluer(&panier(5200, vec!["café"])));
        assert!(regle.evaluer(&panier(3200, vec!["thé"])));
        assert!(!regle.evaluer(&panier(3200, vec!["café"])));
        assert!(!regle.evaluer(&panier(9000, vec!["thé", "vaisselle"])));
    }
}
```

{{% details title="Un indice" %}}
Combien d'octets faudrait-il pour un `Regle::Et(Regle, Regle)` ? Un `Box<Regle>` a toujours la taille d'un pointeur.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Une règle, simple ou composée d'autres règles.
#[derive(Debug)]
pub enum Regle {
    MontantMin(u64),
    Categorie(&'static str),
    Et(Box<Regle>, Box<Regle>),
    Ou(Box<Regle>, Box<Regle>),
    Non(Box<Regle>),
}

/// Ce que la règle regarde dans le panier.
pub struct Panier {
    pub montant_centimes: u64,
    pub categories: Vec<&'static str>,
}

impl Regle {
    pub fn et(self, autre: Regle) -> Regle {
        Regle::Et(Box::new(self), Box::new(autre))
    }

    pub fn ou(self, autre: Regle) -> Regle {
        Regle::Ou(Box::new(self), Box::new(autre))
    }

    pub fn evaluer(&self, panier: &Panier) -> bool {
        match self {
            Regle::MontantMin(m) => panier.montant_centimes >= *m,
            Regle::Categorie(c) => panier.categories.contains(c),
            Regle::Et(a, b) => a.evaluer(panier) && b.evaluer(panier),
            Regle::Ou(a, b) => a.evaluer(panier) || b.evaluer(panier),
            Regle::Non(r) => !r.evaluer(panier),
        }
    }
}
```

Une valeur `Regle` doit avoir une taille connue à la compilation : avec `Et(Regle, Regle)`, elle contiendrait deux règles, qui en contiendraient d'autres, sans fin. `Box<Regle>` place les sous-règles sur le tas ; la règle elle-même ne garde qu'un pointeur. `evaluer` est récursive, comme la donnée, et `&&` et `||` court-circuitent : une règle « ou » dont la première branche est vraie n'évalue pas la seconde. Les méthodes `et` et `ou` cachent les `Box::new` et rendent la règle lisible à la construction.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi12_pointeurs::regles::
   test vi12_pointeurs::regles::tests::port_offert ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
