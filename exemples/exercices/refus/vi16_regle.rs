// VI.16.3 : la macro déclare une variable, que l'appelant croit voir.
macro_rules! verifier_poids {
    ($poids:expr) => {
        let trop_lourd = $poids > 30_000;
    };
}

fn main() {
    verifier_poids!(31_000);
    if trop_lourd {
        println!("refusé");
    }
}
