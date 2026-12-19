//! VI.16.1 : un catalogue écrit comme une table, avec `macro_rules!`.

use std::collections::BTreeMap;

/// `catalogue! { "CAF-0042" => 3490, … }` : une table des prix en centimes.
/// La virgule finale est permise, comme dans `vec!`.
#[macro_export]
macro_rules! catalogue {
    () => { ::std::collections::BTreeMap::<&'static str, u64>::new() };
    ($($reference:literal => $prix:expr),+ $(,)?) => {{
        let mut table = ::std::collections::BTreeMap::<&'static str, u64>::new();
        $(
            if table.insert($reference, $prix).is_some() {
                panic!(concat!("référence en double : ", $reference));
            }
        )+
        table
    }};
}

/// Le catalogue de la boutique.
pub fn boutique() -> BTreeMap<&'static str, u64> {
    catalogue! {
        "CAF-0042" => 3490,
        "THE-0007" => 4590,
        "BOU-0001" => 1890,
    }
}

#[cfg(test)]
mod tests {
    use super::boutique;

    #[test]
    fn trois_produits() {
        let c = boutique();
        assert_eq!(c.len(), 3);
        assert_eq!(c["THE-0007"], 4590);
        assert!(catalogue!().is_empty());
    }

    #[test]
    #[should_panic(expected = "référence en double : CAF-0042")]
    fn doublon_refuse() {
        let _ = catalogue! { "CAF-0042" => 1, "CAF-0042" => 2 };
    }
}
