// Des closures async : une closure qui rend un futur en empruntant son environnement.
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn bloquer<F: Future>(futur: F) -> F::Output {
    let mut futur = pin!(futur);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = futur.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

async fn pour_chaque(references: &[&str], f: impl AsyncFn(&str) -> u32) -> u32 {
    let mut total = 0;
    for r in references {
        total += f(r).await;
    }
    total
}

fn main() {
    let tarif = vec![("CAF-0042", 3490), ("FIL-0007", 200)];
    let prix = async |reference: &str| {
        tarif.iter().find(|(r, _)| *r == reference).map(|(_, p)| *p).unwrap_or(0)
    };
    println!("total : {}", bloquer(pour_chaque(&["CAF-0042", "FIL-0007"], prix)));
}
