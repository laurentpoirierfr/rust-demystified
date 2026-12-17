// async et await, avec un exécuteur minimal écrit à la main (sans crate).
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

fn rien(_: *const ()) {}
fn cloner(p: *const ()) -> RawWaker {
    RawWaker::new(p, &VTABLE)
}
static VTABLE: RawWakerVTable = RawWakerVTable::new(cloner, rien, rien, rien);

fn bloquer<F: Future>(mut futur: F) -> F::Output {
    let reveil = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut cx = Context::from_waker(&reveil);
    let mut futur = unsafe { Pin::new_unchecked(&mut futur) };
    loop {
        if let Poll::Ready(v) = futur.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

async fn prix(reference: &str) -> u32 {
    if reference == "CAF-0042" { 3490 } else { 200 }
}

async fn total() -> u32 {
    prix("CAF-0042").await + prix("FIL-0007").await
}

fn main() {
    println!("total : {}", bloquer(total()));
}
