// Refusé : le bon d'achat n'implémente pas payer, qui n'a pas de version par
// défaut.
trait MoyenDePaiement {
    fn nom(&self) -> String;
    fn payer(&mut self, centimes: u32) -> Result<u32, String>;
}

struct BonAchat;

impl MoyenDePaiement for BonAchat {
    fn nom(&self) -> String {
        "bon".to_string()
    }
}

fn main() {}
