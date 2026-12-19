// VI.5.1, le code de départ.
struct Produit {
    nom: String,
    contenance: String,
}

fn libelle(produit: &Produit) -> &str {
    let texte = format!("{} ({})", produit.nom, produit.contenance);
    &texte
}

fn main() {
    let p = Produit { nom: "Thé vert sencha".into(), contenance: "100 g".into() };
    println!("{}", libelle(&p));
}
