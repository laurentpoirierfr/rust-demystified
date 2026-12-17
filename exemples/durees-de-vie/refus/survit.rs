// Refusé : la référence à la ligne survit à la commande.
struct Commande {
    lignes: Vec<String>,
}

fn main() {
    let premiere;
    {
        let commande = Commande { lignes: vec!["Moulin".to_string()] };
        premiere = &commande.lignes[0];
    } // la commande est libérée ici
    println!("première ligne : {premiere}");
}
