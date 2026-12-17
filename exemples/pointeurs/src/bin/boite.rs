//! Box : un type récursif, une taille connue.

/// Une règle de promotion, éventuellement composée d'autres règles.
#[derive(Debug)]
enum Regle {
    Remise(u32),
    Seuil { minimum: u32, sinon: Box<Regle> },
    Cumul(Box<Regle>, Box<Regle>),
}

fn applique(regle: &Regle, centimes: u32) -> u32 {
    match regle {
        Regle::Remise(taux) => centimes - centimes * taux / 100,
        Regle::Seuil { minimum, sinon } => {
            if centimes >= *minimum {
                centimes
            } else {
                applique(sinon, centimes)
            }
        }
        Regle::Cumul(a, b) => applique(b, applique(a, centimes)),
    }
}

fn main() {
    let noel = Regle::Cumul(
        Box::new(Regle::Remise(10)),
        Box::new(Regle::Seuil {
            minimum: 5000,
            sinon: Box::new(Regle::Remise(5)),
        }),
    );
    println!("-- {noel:?}");
    for prix in [3490, 7990] {
        println!("   {prix} → {}", applique(&noel, prix));
    }
    println!(
        "-- tailles : Regle {} octets, Box<Regle> {} octets, Option<Box<Regle>> {} octets",
        size_of::<Regle>(),
        size_of::<Box<Regle>>(),
        size_of::<Option<Box<Regle>>>()
    );
}
