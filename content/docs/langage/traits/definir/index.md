---
title: "II.8.1 Définir et implémenter"
weight: 1
---

# II.8.1 Définir et implémenter

## Le trait `MoyenDePaiement`

([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/traits/src/lib.rs))

```rust
pub trait MoyenDePaiement {
    /// Le nom affiché au client.
    fn nom(&self) -> String;

    /// Les frais facturés par la boutique pour ce moyen : aucun par défaut.
    fn frais(&self, _montant: Centimes) -> Centimes {
        Centimes(0)
    }

    /// Paie au plus `montant`, et rend ce qui a été payé.
    fn payer(&mut self, montant: Centimes) -> Result<Centimes, String>;
}
```

Trois méthodes, dont une avec une **implémentation par défaut** : `frais`
rend zéro, sauf pour les types qui la redéfinissent. Le bon d'achat
n'implémente que les deux autres :

```rust
impl MoyenDePaiement for BonAchat {
    fn nom(&self) -> String {
        format!("bon {} (solde {})", self.code, self.solde)
    }

    fn payer(&mut self, montant: Centimes) -> Result<Centimes, String> {
        if self.solde.0 == 0 {
            return Err("bon épuisé".to_string());
        }
        let paye = Centimes(montant.0.min(self.solde.0));
        self.solde = Centimes(self.solde.0 - paye.0);
        Ok(paye)
    }
}
```

La carte redéfinit `frais` pour sa commission, le virement pour ses 0,50 €
fixes. Un type qui oublie une méthode sans version par défaut est refusé.
Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- rustc --edition 2024 refus/methode_manquante.rs
error[E0046]: not all trait items implemented, missing: `payer`
  --> refus/methode_manquante.rs:10:1
   |
 5 |     fn payer(&mut self, centimes: u32) -> Result<u32, String>;
   |     ---------------------------------------------------------- `payer` from trait
...
10 | impl MoyenDePaiement for BonAchat {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `payer` in implementation
```

## Payer en plusieurs fois

Une commande de 87,40 € se paie avec un bon de 25 €, une carte plafonnée à
50 €, et un virement pour le reste. Les trois moyens, de types différents,
sont rangés dans un même vecteur de `Box<dyn MoyenDePaiement>` (voir la
[page suivante](../dynamique/)) :

```rust
pub fn payer_avec(moyens: &mut [Box<dyn MoyenDePaiement>], total: Centimes) -> Vec<String> {
    let mut reste = total;
    let mut journal = Vec::new();
    for moyen in moyens.iter_mut() {
        if reste.0 == 0 {
            break;
        }
        let nom = moyen.nom();
        match moyen.payer(reste) {
            Ok(paye) => {
                reste = Centimes(reste.0 - paye.0);
                journal.push(format!("{nom} : {paye} payés, reste {reste}"));
            }
            Err(motif) => journal.push(format!("{nom} : refusé, {motif}")),
        }
    }
    journal
}
```

```text
== 1. définir et implémenter
-- cargo run --release --bin paiement
-- commande de 87,40 €, trois moyens
   bon NOEL25 (solde 25,00 €) : 25,00 € payés, reste 62,40 €
   carte …1234 : refusé, plafond de 50,00 € dépassé
   virement FR76 : 62,40 € payés, reste 0,00 €
-- frais facturés
   bon NOEL25 (solde 0,00 €)    0,00 €
   carte …1234                  0,87 €
   virement FR76                0,50 €
```

`payer_avec` ne connaît aucun des trois types : elle ne connaît que le
trait. Ajouter un quatrième moyen (un portefeuille électronique) ne demande
qu'un nouveau type et son `impl`, sans toucher à `payer_avec`.

## La règle de l'orphelin

On peut implémenter un trait pour un type à une condition : **le trait ou le
type doit appartenir à la crate courante**. La boutique peut implémenter son
trait `MoyenDePaiement` pour un type de la bibliothèque standard, ou le trait
standard `Display` pour son type `Centimes`. Elle ne peut pas implémenter
`Display`, étranger, pour `Vec<u32>`, étranger aussi :

```text
-- rustc --edition 2024 refus/orphelin.rs
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
 --> refus/orphelin.rs:5:1
  |
5 | impl fmt::Display for Vec<u32> {
  | ^^^^^^^^^^^^^^^^^^^^^^--------
  |                       |
  |                       `Vec` is not defined in the current crate
  |
  = note: impl doesn't have any local type before any uncovered type parameters
  = note: for more information see https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules
  = note: define and implement a trait or new type instead
```

Sans cette règle, deux crates pourraient donner deux affichages différents à
`Vec<u32>`, et un programme qui les utilise toutes les deux ne saurait pas
lequel choisir. La solution proposée par le compilateur est celle du
[chapitre II.6](../../enumerations/structures/) : un nouveau type,
`struct Montants(Vec<u32>)`, qui appartient à la crate.
