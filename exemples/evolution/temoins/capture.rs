// Les closures capturent des champs séparés en 2021, la structure entière avant.
struct Commande {
    client: String,
    lignes: Vec<u32>,
}

fn main() {
    let mut c = Commande { client: String::from("c-17"), lignes: vec![3490, 200] };
    let mut ajouter = |prix| c.lignes.push(prix);
    let nom = &c.client;
    ajouter(4900);
    println!("{} : {:?}", nom, c.lignes);
}
