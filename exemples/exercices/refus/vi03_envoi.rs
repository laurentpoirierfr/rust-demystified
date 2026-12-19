// VI.3.1, le code de départ.
struct Commande {
    numero: u32,
    email: String,
}

fn confirmation(commande: Commande) -> String {
    format!("À {} : commande {} confirmée", commande.email, commande.numero)
}

fn archiver(commande: Commande, archive: &mut Vec<Commande>) {
    archive.push(commande);
}

fn main() {
    let commande = Commande { numero: 42, email: "ana@exemple.fr".into() };
    let mut archive = Vec::new();
    let texte = confirmation(commande);
    archiver(commande, &mut archive);
    println!("{texte}, {} archivée", archive.len());
}
