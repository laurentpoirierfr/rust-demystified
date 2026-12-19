---
title: "VI.3.3 La réservation qui se rend seule"
weight: 3
---

# VI.3.3 La réservation qui se rend seule

*Reprend le chapitre [II.3 La possession](../../../../langage/possession/) · `Drop`, `self` consommé, panique*

## L'énoncé

Écrire `reserver(stock: &Cell<u32>, quantite: u32) -> Option<Reservation>`, qui met des articles de côté. Une réservation abandonnée, oubliée ou détruite par une panique rend ses articles au stock ; `confirmer(self)` les garde définitivement.

## Les tests à faire passer

Ils sont dans [`src/vi03_possession/reservation.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi03_possession/reservation.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abandonnee_elle_rend_le_stock() {
        let stock = Cell::new(10);
        {
            let _r = reserver(&stock, 3).expect("stock suffisant");
            assert_eq!(stock.get(), 7);
        }
        assert_eq!(stock.get(), 10);
    }

    #[test]
    fn confirmee_elle_le_garde() {
        let stock = Cell::new(10);
        reserver(&stock, 3).expect("stock suffisant").confirmer();
        assert_eq!(stock.get(), 7);
    }

    #[test]
    fn pas_plus_que_le_stock() {
        let stock = Cell::new(2);
        assert!(reserver(&stock, 3).is_none());
        assert_eq!(stock.get(), 2);
    }

    #[test]
    fn meme_pendant_une_panique() {
        let stock = Cell::new(10);
        let resultat = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _r = reserver(&stock, 4);
            panic!("le paiement a planté");
        }));
        assert!(resultat.is_err());
        assert_eq!(stock.get(), 10);
    }
}
```

{{% details title="Un indice" %}}
Implémenter `Drop` pour `Reservation` : `drop` est appelée quand la réservation disparaît, quelle qu'en soit la raison. Un champ `confirmee` dit s'il faut rendre le stock. `Cell` permet de modifier le stock à travers une référence partagée (chapitre II.12).
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::cell::Cell;

/// Des articles mis de côté. Sans confirmation, ils retournent au stock
/// quand la réservation est détruite, quelle qu'en soit la raison.
pub struct Reservation<'a> {
    stock: &'a Cell<u32>,
    quantite: u32,
    confirmee: bool,
}

/// Met `quantite` articles de côté, si le stock suffit.
pub fn reserver(stock: &Cell<u32>, quantite: u32) -> Option<Reservation<'_>> {
    let reste = stock.get().checked_sub(quantite)?;
    stock.set(reste);
    Some(Reservation {
        stock,
        quantite,
        confirmee: false,
    })
}

impl Reservation<'_> {
    /// La commande est payée : les articles ne reviendront pas au stock.
    /// `self` est pris : la réservation n'existe plus ensuite.
    pub fn confirmer(mut self) {
        self.confirmee = true;
    }
}

impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        if !self.confirmee {
            self.stock.set(self.stock.get() + self.quantite);
        }
    }
}
```

La réservation possède la responsabilité de rendre le stock : `drop` s'exécute à la fin du bloc, au retour d'une fonction, ou pendant le déroulement d'une panique, comme le montre le dernier test. `confirmer(mut self)` prend la réservation par valeur : après l'appel, elle n'existe plus pour l'appelant, et son `drop`, exécuté à la fin de `confirmer`, voit `confirmee` à vrai. La référence `&'a Cell<u32>` garantit que la réservation ne survit pas au stock (chapitre II.5).

Sortie du script [`demo.sh`](../envoi/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi03_possession::reservation::
   test vi03_possession::reservation::tests::abandonnee_elle_rend_le_stock ... ok
   test vi03_possession::reservation::tests::confirmee_elle_le_garde ... ok
   test vi03_possession::reservation::tests::meme_pendant_une_panique ... ok
   test vi03_possession::reservation::tests::pas_plus_que_le_stock ... ok
   test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Une fonction qui n'a besoin que de lire prend `&T` ; celle qui garde la valeur la prend par valeur, et le dit dans sa signature.
- `Copy` pour les petites valeurs sans tas (un montant), `Clone` explicite pour le reste (une fiche avec son nom) : le coût se voit dans le code.
- `Drop` libère au moment précis où le propriétaire disparaît, y compris pendant une panique : la ressource ne dépend plus de la discipline de l'appelant.
