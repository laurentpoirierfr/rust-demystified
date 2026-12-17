// Refusé : un trait dont une méthode rend Self ne peut pas servir d'objet
// trait : derrière un dyn, la taille de Self est inconnue.
trait MoyenDePaiement {
    fn nom(&self) -> String;
    fn dupliquer(&self) -> Self;
}

struct Carte;

impl MoyenDePaiement for Carte {
    fn nom(&self) -> String {
        "carte".to_string()
    }
    fn dupliquer(&self) -> Self {
        Carte
    }
}

fn main() {
    let moyens: Vec<Box<dyn MoyenDePaiement>> = vec![Box::new(Carte)];
    println!("{}", moyens.len());
}
