// Refusé : un verrou std tenu pendant un .await, dans une tâche qu'un
// exécuteur multi-thread pourrait reprendre sur un autre thread.
use std::future::Future;
use std::sync::Mutex;

/// Comme tokio::spawn : la tâche doit pouvoir changer de thread.
fn lancer<F: Future + Send + 'static>(_tache: F) {}

async fn payer() {}

static STOCK: Mutex<i64> = Mutex::new(1);

fn main() {
    lancer(async {
        let mut stock = STOCK.lock().unwrap();
        payer().await;
        *stock -= 1;
    });
}
