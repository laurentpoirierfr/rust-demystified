// VI.15.1 : le champ est privé, la construction directe est refusée.
mod tarif {
    pub struct Prix {
        centimes: u64,
    }

    impl Prix {
        pub fn new(centimes: u64) -> Option<Prix> {
            (centimes > 0).then_some(Prix { centimes })
        }

        pub fn centimes(&self) -> u64 {
            self.centimes
        }
    }
}

fn main() {
    let gratuit = tarif::Prix { centimes: 0 };
    println!("{} {:?}", gratuit.centimes(), tarif::Prix::new(3490).map(|p| p.centimes()));
}
