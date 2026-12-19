//! VI.15.2 : une façade, et ce qui reste interne.

pub mod boutique {
    mod catalogue {
        /// `pub(super)` : visible dans `boutique` et ses sous-modules, pas au-delà.
        pub(super) fn prix_catalogue(reference: &str) -> Option<u64> {
            match reference {
                "CAF-0042" => Some(3490),
                "THE-0007" => Some(4590),
                _ => None,
            }
        }

        #[derive(Debug, PartialEq)]
        pub struct Produit {
            pub reference: String,
            pub prix_centimes: u64,
        }

        pub fn chercher(reference: &str) -> Option<Produit> {
            Some(Produit {
                reference: reference.into(),
                prix_centimes: prix_catalogue(reference)?,
            })
        }
    }

    mod panier {
        use super::catalogue::prix_catalogue;

        #[derive(Default)]
        pub struct Panier {
            references: Vec<String>,
        }

        impl Panier {
            pub fn ajouter(&mut self, reference: &str) -> bool {
                let connu = prix_catalogue(reference).is_some();
                if connu {
                    self.references.push(reference.into());
                }
                connu
            }

            pub fn total_centimes(&self) -> u64 {
                self.references
                    .iter()
                    .filter_map(|r| prix_catalogue(r))
                    .sum()
            }
        }
    }

    // La façade : ce que les appelants voient, à un seul niveau.
    pub use catalogue::{Produit, chercher};
    pub use panier::Panier;
}

#[cfg(test)]
mod tests {
    use super::boutique::{self, Panier};

    #[test]
    fn par_la_facade() {
        assert_eq!(
            boutique::chercher("CAF-0042").map(|p| p.prix_centimes),
            Some(3490)
        );
        let mut panier = Panier::default();
        assert!(panier.ajouter("CAF-0042") && panier.ajouter("THE-0007"));
        assert!(!panier.ajouter("XXX-0000"));
        assert_eq!(panier.total_centimes(), 8080);
    }
}
