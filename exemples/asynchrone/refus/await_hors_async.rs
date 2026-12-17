// Refusé : .await n'existe que dans une fonction ou un bloc async.
async fn envoyer() -> u32 {
    42
}

fn main() {
    let n = envoyer().await;
    println!("{n}");
}
