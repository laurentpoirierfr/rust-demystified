//! Chapitre II.16 : des macros pour la boutique.

pub use boutique_derive::Fiche;

#[derive(Debug, Clone, PartialEq)]
pub struct Produit {
    pub reference: &'static str,
    pub nom: &'static str,
    pub centimes: u32,
}

/// Un catalogue de test, écrit comme un tableau :
///
/// ```
/// let produits = macros::catalogue! {
///     "REF-1" => "Moulin", 34,90;
///     "REF-2" => "Filtre", 0,20;
/// };
/// assert_eq!(produits[1].centimes, 20);
/// ```
#[macro_export]
macro_rules! catalogue {
    ( $( $reference:literal => $nom:literal, $euros:literal , $cents:literal );* $(;)? ) => {
        vec![
            $( $crate::Produit {
                reference: $reference,
                nom: $nom,
                centimes: $euros * 100 + $cents,
            } ),*
        ]
    };
}

/// Génère une fonction de test par cas : `nom: (entrée, attendu)`.
#[macro_export]
macro_rules! cas_de_remise {
    ( $fonction:path ; $( $nom:ident : ($brut:expr, $articles:expr) => $attendu:expr ),* $(,)? ) => {
        $(
            #[test]
            fn $nom() {
                assert_eq!($fonction($brut, $articles), $attendu, "brut {} pour {} articles", $brut, $articles);
            }
        )*
    };
}

/// 5 % à partir de 10 articles, 10 % à partir de 50.
pub fn remise(brut: u32, articles: u32) -> u32 {
    match articles {
        50.. => brut / 10,
        10.. => brut * 5 / 100,
        _ => 0,
    }
}

/// Une macro qui compte ses arguments : récursive.
#[macro_export]
macro_rules! compte {
    () => { 0usize };
    ($tete:tt $($reste:tt)*) => { 1usize + $crate::compte!($($reste)*) };
}

/// Hygiène : la variable `total` de la macro n'est pas celle de l'appelant.
#[macro_export]
macro_rules! plus_port {
    ($e:expr) => {{
        let total = 490;
        $e + total
    }};
}
