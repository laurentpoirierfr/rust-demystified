// VI.14.3, le code de départ : un compteur sous std::sync::Mutex, tenu pendant un .await.
// `lancer` exige un futur `Send`, comme `tokio::spawn`.
use std::future::Future;
use std::sync::Mutex;

fn lancer<F: Future + Send + 'static>(_f: F) {}

static EN_COURS: Mutex<usize> = Mutex::new(0);

async fn appel_fournisseur() {}

fn main() {
    lancer(async {
        let mut n = EN_COURS.lock().unwrap();
        *n += 1;
        appel_fournisseur().await;
        *n -= 1;
    });
}
