// impl Trait capture les durées de vie : explicitement en 2021, toutes en 2024.
fn cheres(prix: &[u32], seuil: u32) -> impl Iterator<Item = u32> {
    prix.iter().copied().filter(move |&p| p > seuil)
}

fn main() {
    let prix = vec![3490, 200, 4900];
    let c: Vec<u32> = cheres(&prix, 1000).collect();
    println!("{:?}", c);
}
