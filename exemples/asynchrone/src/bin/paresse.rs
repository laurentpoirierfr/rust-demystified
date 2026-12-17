//! Une future ne fait rien tant qu'on ne l'attend pas ; un exécuteur
//! minimal, écrit à la main, la fait avancer.

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};

async fn preparer_email(commande: u32) -> String {
    println!("   préparation de l'e-mail {commande}");
    format!("Votre commande {commande} est confirmée")
}

/// Une future qui rend la main `n` fois avant d'être prête : comme une
/// réponse réseau qui n'est pas encore arrivée.
struct Attente {
    restant: u32,
}

impl Future for Attente {
    type Output = &'static str;
    fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.restant == 0 {
            Poll::Ready("réponse du serveur")
        } else {
            self.restant -= 1;
            cx.waker().wake_by_ref(); // « rappelle-moi »
            Poll::Pending
        }
    }
}

/// Le réveil le plus simple : il compte les réveils.
struct Reveil(AtomicUsize);

impl Wake for Reveil {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

/// Un exécuteur minimal : appelle poll jusqu'à Ready, et compte les appels.
fn bloquer_sur<F: Future>(future: F) -> (F::Output, u32) {
    let reveil = Arc::new(Reveil(AtomicUsize::new(0)));
    let waker = Waker::from(Arc::clone(&reveil));
    let mut cx = Context::from_waker(&waker);
    let mut future = pin!(future);
    let mut appels = 0;
    loop {
        appels += 1;
        if let Poll::Ready(resultat) = future.as_mut().poll(&mut cx) {
            return (resultat, appels);
        }
    }
}

fn main() {
    println!("-- appel de preparer_email(42)");
    let future = preparer_email(42);
    println!(
        "-- la future existe, rien n'a été préparé ; taille {} octets",
        size_of_val(&future)
    );
    let (texte, appels) = bloquer_sur(future);
    println!("-- après bloquer_sur : « {texte} », {appels} appel à poll");

    let (reponse, appels) = bloquer_sur(async {
        let r = Attente { restant: 3 }.await;
        format!("{r} reçue")
    });
    println!("-- Attente {{ restant: 3 }} : « {reponse} », {appels} appels à poll");
    println!("-- future jamais attendue :");
    let _oubliee = preparer_email(7);
    println!("   (rien n'a été préparé)");
}
