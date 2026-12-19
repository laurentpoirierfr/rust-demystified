//! VI.11.3 : les références à commander, avec des ensembles.

use std::collections::BTreeSet;

/// Ce qui est commandé et absent de l'entrepôt, trié.
pub fn a_reapprovisionner<'a>(commandees: &[&'a str], en_stock: &[&'a str]) -> BTreeSet<&'a str> {
    let commandees: BTreeSet<&str> = commandees.iter().copied().collect();
    let en_stock: BTreeSet<&str> = en_stock.iter().copied().collect();
    commandees.difference(&en_stock).copied().collect()
}

/// Les références présentes dans les deux entrepôts.
pub fn en_double<'a>(lyon: &[&'a str], lille: &[&'a str]) -> Vec<&'a str> {
    let lyon: BTreeSet<&str> = lyon.iter().copied().collect();
    let lille: BTreeSet<&str> = lille.iter().copied().collect();
    lyon.intersection(&lille).copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn difference() {
        let manque = a_reapprovisionner(
            &["CAF-0042", "THE-0007", "CAF-0042", "EPI-0003"],
            &["THE-0007"],
        );
        assert_eq!(
            manque.into_iter().collect::<Vec<_>>(),
            ["CAF-0042", "EPI-0003"]
        );
    }

    #[test]
    fn intersection() {
        assert_eq!(
            en_double(
                &["THE-0007", "CAF-0042", "BOU-0001"],
                &["BOU-0001", "THE-0007"]
            ),
            ["BOU-0001", "THE-0007"]
        );
    }
}
