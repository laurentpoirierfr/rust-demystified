// Une crate de 2018, à migrer vers l'édition 2021 avec cargo fix --edition.
trait Remise {
    fn appliquer(&self, prix: u32) -> u32;
}

struct Soldes;

impl Remise for Soldes {
    fn appliquer(&self, prix: u32) -> u32 {
        prix * 80 / 100
    }
}

fn tranche(quantite: u32) -> &'static str {
    match quantite {
        0...9 => "détail",
        _ => "gros",
    }
}

fn main() {
    let remise: Box<Remise> = Box::new(Soldes);
    let prix = [3490, 200, 4900];
    let remises: Vec<u32> = prix.into_iter().map(|p| remise.appliquer(*p)).collect();
    println!("{:?} ; {} ; {}", remises, tranche(3), tranche(50));
}
