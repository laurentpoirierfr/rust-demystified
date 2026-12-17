// Refusé : le prix est écrit avec un point ; la macro attend une virgule.
macro_rules! catalogue {
    ( $( $reference:literal => $nom:literal, $euros:literal , $cents:literal );* ) => {
        vec![ $( ($reference, $nom, $euros * 100 + $cents) ),* ]
    };
}

fn main() {
    let produits = catalogue! { "REF-1" => "Moulin", 34.90 };
    println!("{}", produits.len());
}
