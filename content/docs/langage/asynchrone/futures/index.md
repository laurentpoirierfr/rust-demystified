---
title: "II.14.1 Des futures paresseuses"
weight: 1
---

# II.14.1 Des futures paresseuses

## Appeler n'est pas exécuter

([`src/bin/paresse.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/asynchrone/src/bin/paresse.rs))

```rust
async fn preparer_email(commande: u32) -> String {
    println!("   préparation de l'e-mail {commande}");
    format!("Votre commande {commande} est confirmée")
}
```

Le programme appelle `preparer_email(42)`, affiche une ligne, puis confie la
future à un exécuteur. Sortie du script [`demo.sh`](demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 1. des futures paresseuses
-- cargo run --release --bin paresse
-- appel de preparer_email(42)
-- la future existe, rien n'a été préparé ; taille 8 octets
   préparation de l'e-mail 42
-- après bloquer_sur : « Votre commande 42 est confirmée », 1 appel à poll
```

L'appel n'a rien exécuté : il a construit une structure de 8 octets qui
contient l'argument et l'état du calcul (pas encore commencé). Le corps ne
s'exécute qu'à la demande de l'exécuteur. Une future jamais attendue ne
s'exécute jamais :

```text
-- future jamais attendue :
   (rien n'a été préparé)
```

C'est le contraire de JavaScript, où une `Promise` démarre dès sa création,
et de Go, où `go f()` lance la goroutine aussitôt. Le compilateur avertit
d'ailleurs quand une future est créée puis ignorée.

## `poll` : le contrat d'une future

Une future implémente le trait `Future`, et sa seule méthode `poll`, qui
rend `Poll::Ready(valeur)` quand le résultat est là, ou `Poll::Pending` s'il
faut attendre. Dans ce cas, elle s'engage à **réveiller** l'exécuteur, par
le `Waker` du contexte, quand elle pourra avancer : la réponse est arrivée
sur le réseau, le délai est écoulé.

```rust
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
```

Le compilateur transforme chaque fonction `async` en une telle structure :
une **machine à états**, avec un état par `.await`, et les variables locales
qui doivent survivre d'un état à l'autre. `Pin` garantit que cette
structure ne bougera plus en mémoire une fois commencée, car elle peut
contenir des références vers ses propres champs.

## Un exécuteur en trente lignes

Un exécuteur appelle `poll` jusqu'à obtenir `Ready`. Le plus simple :

```rust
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
```

```text
-- Attente { restant: 3 } : « réponse du serveur reçue », 4 appels à poll
```

Trois `Pending`, puis `Ready` : quatre appels. Le bloc `async` qui attend
`Attente` a transmis chaque `Pending` vers le haut, sans rien faire d'autre.

Cet exécuteur tourne en boucle au lieu de dormir jusqu'au réveil, et ne
gère qu'une future. Un vrai exécuteur, comme Tokio, garde une file de
milliers de tâches, n'interroge que celles qui ont été réveillées, dort
quand aucune ne l'est, et s'appuie sur `epoll` (Linux) ou `kqueue` (macOS)
pour savoir quand une connexion réseau a des données.

## `.await` n'existe que dans `async`

```text
-- rustc --edition 2024 refus/await_hors_async.rs
error[E0728]: `await` is only allowed inside `async` functions and blocks
 --> refus/await_hors_async.rs:7:23
  |
6 | fn main() {
  | --------- this is not `async`
7 |     let n = envoyer().await;
  |                       ^^^^^ only allowed inside `async` functions and blocks
```

Une fonction ordinaire ne peut pas rendre la main au milieu de son exécution
: elle n'a pas d'état à reprendre. Le passage du monde synchrone au monde
asynchrone se fait à un endroit, par un exécuteur :
`#[tokio::main]` sur `main`, ou `Runtime::block_on`.
