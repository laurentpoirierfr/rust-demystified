// Refusé : le module tarifs n'est pas public.
mod boutique {
    mod tarifs {
        pub fn remise_quantite(brut: u32) -> u32 {
            brut * 5 / 100
        }
    }
}

fn main() {
    println!("{}", boutique::tarifs::remise_quantite(10_000));
}
