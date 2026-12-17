// Refusé : Secret<T> n'implémente pas Display ; « % » ne l'affiche pas.
use traces::Secret;

fn main() {
    let carte = Secret::new(String::from("4970101234569012"));
    tracing::info!(%carte, "paiement");
}
