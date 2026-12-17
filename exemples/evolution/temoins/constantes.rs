// Des génériques constants : la taille fait partie du type.
#[derive(Debug)]
struct Palette<const N: usize> {
    cartons: [u32; N],
}

impl<const N: usize> Palette<N> {
    fn poids(&self) -> u32 {
        self.cartons.iter().sum()
    }

    fn nombre(&self) -> usize {
        N // la constante est connue à la compilation
    }
}

fn main() {
    let petite = Palette { cartons: [12, 8] };
    let grande = Palette { cartons: [12, 8, 15, 9] };
    println!("{} cartons, {} kg", petite.nombre(), petite.poids());
    println!("{} cartons, {} kg", grande.nombre(), grande.poids());
}
