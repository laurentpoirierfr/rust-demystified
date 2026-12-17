// Accepté avec un avertissement : le Result du paiement est ignoré.
fn payer(centimes: u32) -> Result<String, String> {
    if centimes > 10_000 { Err("plafond dépassé".to_string()) } else { Ok("PAY-1".to_string()) }
}

fn main() {
    payer(25_000);
    println!("commande expédiée");
}
