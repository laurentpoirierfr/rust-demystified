---
title: "III.5.1 Des tâches qui ne bloquent pas"
weight: 1
---

# III.5.1 Des tâches qui ne bloquent pas

## Des tâches, pas des threads

`#[tokio::main]` démarre l'exécuteur et lui confie `main`. `tokio::spawn`
lui confie une nouvelle **tâche** : un futur qu'il fera avancer en même
temps que les autres. Une tâche coûte quelques centaines d'octets ; on en
lance des dizaines de milliers.

Par défaut, l'exécuteur est **multithread** : autant de threads que de cœurs,
chacun avec sa file de tâches, et les threads inoccupés **volent** des
tâches aux autres. Une tâche peut donc changer de thread à chaque `.await`.

Le travail d'une tâche avance entre deux `.await`. Pendant ce temps, rien
ne peut l'interrompre : la coopération repose sur le code. C'est le premier
piège.

## L'appel bloquant

Un battement toutes les 100 ms, et, pendant ce temps, un calcul synchrone de
350 ms, appelé directement dans une tâche puis confié à `spawn_blocking`
([`src/bin/bloquer.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/tokio-boutique/src/bin/bloquer.rs)).
L'exécuteur n'a ici qu'un thread (`flavor = "current_thread"`) pour rendre
l'effet visible ; avec plusieurs threads, il faut autant d'appels bloquants
que de threads pour tout geler, ce qui arrive sous charge.

```rust
    let resultat = if mode == "bloquant" {
        calcul_lourd()
    } else {
        tokio::task::spawn_blocking(calcul_lourd).await.unwrap()
    };
```

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. des tâches qui ne bloquent pas
-- cargo run --release --bin bloquer -- bloquant
   bloquant        calcul 42 · battements à [0, 100, 470, 470, 470, 500] ms
-- cargo run --release --bin bloquer -- spawn_blocking
   spawn_blocking  calcul 42 · battements à [0, 100, 200, 300, 400, 500] ms
```

Appelé directement, le calcul garde le thread de 120 à 470 ms : les
battements de 200, 300 et 400 ms n'ont pas lieu, puis trois arrivent à la
fois. Dans un service, ce sont toutes les requêtes en cours qui attendent.
`spawn_blocking` envoie le calcul sur un **groupe de threads séparé**, prévu
pour cela, et la tâche l'attend avec un `.await` qui libère le thread.

Ce qui bloque : `std::thread::sleep`, les fichiers de `std::fs`, un pilote de
base de données synchrone, un calcul de plus de quelques centaines de
microsecondes (hachage de mot de passe, compression, génération de PDF),
un `Mutex` de la bibliothèque standard tenu longtemps. Tokio offre des
équivalents asynchrones pour le temps, les fichiers et le réseau.

## L'exigence `Send`

Puisqu'une tâche peut changer de thread à chaque `.await`, tout ce qu'elle
garde **à travers** un `.await` doit pouvoir changer de thread :

```text
-- cargo build --features refus --example rc_tache
error: future cannot be sent between threads safely
   --> tokio-boutique/refus/rc_tache.rs:7:5
…
    = help: within `{async block@tokio-boutique/refus/rc_tache.rs:7:18: 7:23}`, the trait `Send` is not implemented for `Rc<Vec<&str>>`
note: future is not `Send` as this value is used across an await
   --> tokio-boutique/refus/rc_tache.rs:9:34
    |
  8 |         let panier = Rc::new(vec!["Moulin"]);
    |             ------ has type `Rc<Vec<&str>>` which is not `Send`
  9 |         tokio::task::yield_now().await;
    |                                  ^^^^^ await occurs here, with `panier` maybe used later
```

Le compilateur désigne la variable et le `.await` qu'elle traverse. Les
remèdes : `Arc` au lieu de `Rc` ; terminer l'usage de la valeur avant le
`.await` ; ou, pour un `MutexGuard` de la bibliothèque standard (qui n'est
pas `Send` non plus), le relâcher avant le `.await`, ou prendre le `Mutex`
de Tokio. En Go, rien n'empêche une goroutine de partager une valeur non
protégée ; le détecteur de courses le trouve parfois, à l'exécution.
