// Des types associés génériques : un type associé qui emprunte à self.
trait Source {
    type Lot<'a>
    where
        Self: 'a;
    fn lot<'a>(&'a self, debut: usize) -> Self::Lot<'a>;
}

/// Les ventes quotidiennes ; un lot est une fenêtre de trois jours, empruntée.
struct Ventes(Vec<u32>);

impl Source for Ventes {
    type Lot<'a> = &'a [u32];
    fn lot<'a>(&'a self, debut: usize) -> &'a [u32] {
        &self.0[debut..debut + 3]
    }
}

/// Générique sur toute source : le type du lot dépend de l'emprunt de `s`.
fn deux_lots<S: Source>(s: &S) -> (S::Lot<'_>, S::Lot<'_>) {
    (s.lot(0), s.lot(3))
}

fn main() {
    let ventes = Ventes(vec![12, 9, 15, 7, 20, 11]);
    let (premier, second) = deux_lots(&ventes);
    println!("lots de trois jours : {:?} puis {:?}", premier, second);
}
