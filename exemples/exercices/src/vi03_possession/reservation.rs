//! VI.3.3 : une réservation de stock qui se rend toute seule.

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
