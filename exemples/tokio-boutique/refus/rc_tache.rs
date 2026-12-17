// Refusé : tokio::spawn peut déplacer la tâche d'un thread à l'autre ; un Rc
// gardé à travers un .await rend la tâche non Send.
use std::rc::Rc;

#[tokio::main]
async fn main() {
    tokio::spawn(async {
        let panier = Rc::new(vec!["Moulin"]);
        tokio::task::yield_now().await;
        println!("{}", panier.len());
    })
    .await
    .unwrap();
}
